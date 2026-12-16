//! Command-line entry point for extracting a local cartridge to an asset directory.

use openburseg::native_storage;
use std::{
    env, fs,
    path::{Path, PathBuf},
    process::ExitCode,
};

/// Command-line syntax and defaults.
const USAGE: &str = "Usage: openburseg-extractor [ROM] [-o ASSET-DIRECTORY]\n\
                     Without ROM, look for a Dune cartridge next to the executable, then in the working directory.\n\
                     -o DIR  Extract into a new or empty directory (default: assets next to saves).\n\
                     -h      Show this help.";

/// Select the first matching cartridge filename in a directory.
/// - `directory` Directory to search.
/// Returns the lexicographically first Dune cartridge path, if found.
fn find_rom(directory: &Path) -> Option<PathBuf> {
    fs::read_dir(directory)
        .ok()?
        .filter_map(Result::ok)
        .map(|entry| entry.path())
        .filter(|path| {
            native_storage::has_rom_extension(path)
                && path.file_stem().is_some_and(|stem| {
                    stem.to_string_lossy().to_ascii_lowercase().contains("dune")
                })
                && path.is_file()
        })
        .min()
}

/// Run the extractor with explicit arguments or default paths.
/// Returns success after help or extraction, or the error that interrupted it.
fn run() -> Result<(), String> {
    let mut args = env::args_os().skip(1);
    let mut rom = None;
    let mut output = None;
    while let Some(arg) = args.next() {
        match arg.to_str() {
            Some("-h" | "--help") => {
                println!("{USAGE}");
                return Ok(());
            }
            Some("-o") if output.is_none() => {
                output = Some(PathBuf::from(
                    args.next()
                        .filter(|value| {
                            !value.as_encoded_bytes().starts_with(b"-") && !value.is_empty()
                        })
                        .ok_or(USAGE)?,
                ));
            }
            _ if rom.is_none() && !arg.as_encoded_bytes().starts_with(b"-") && !arg.is_empty() => {
                rom = Some(PathBuf::from(arg));
            }
            _ => return Err(USAGE.into()),
        }
    }
    let rom = rom
        .or_else(|| native_storage::executable_directory().ok().as_deref().and_then(find_rom))
        .or_else(|| env::current_dir().ok().as_deref().and_then(find_rom))
        .ok_or("No Dune ROM found next to the executable or in the working directory. Pass the ROM path as an argument.")?;
    let output = match output {
        Some(path) => path,
        None => native_storage::assets_directory().map_err(|error| error.to_string())?,
    };
    let report = openburseg_extractor::extract(&rom, &output)?;
    println!(
        "Extracted {} game resources ({} bytes) into {}",
        report.assets,
        report.bytes,
        output.display()
    );
    #[cfg(windows)]
    wait_for_enter();
    Ok(())
}

/// Keep an interactive Windows console open for up to five seconds after extraction.
#[cfg(windows)]
fn wait_for_enter() {
    use std::{
        io::{self, IsTerminal},
        sync::mpsc,
        thread,
        time::Duration,
    };

    if !io::stdin().is_terminal() {
        return;
    }
    println!("Press Enter to close now, or wait 5 seconds.");
    let (sender, receiver) = mpsc::channel();
    let input_sender = sender.clone();
    thread::spawn(move || {
        let mut line = String::new();
        if io::stdin().read_line(&mut line).is_ok() && line.ends_with('\n') {
            let _ = input_sender.send(());
        }
    });
    let _ = receiver.recv_timeout(Duration::from_secs(5));
    drop(sender);
}

/// Run the program entry point.
/// Returns the process exit status.
fn main() -> ExitCode {
    match run() {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("{error}");
            ExitCode::FAILURE
        }
    }
}
