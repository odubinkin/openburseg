//! Link the extractor artwork into its Windows executable.

use std::{env, io};

#[path = "../branding/windows_resources.rs"]
mod windows_resources;

/// Compile the Windows icon for the standalone extractor.
/// Returns a resource preparation or compiler error.
fn main() -> io::Result<()> {
    /// Extractor artwork derived from the game icon.
    const PNG: &str = "../branding/openburseg-extractor-icon.png";
    println!("cargo:rerun-if-changed={PNG}");
    println!("cargo:rerun-if-env-changed=OPENBURSEG_RC");
    if env::var("CARGO_CFG_TARGET_OS").as_deref() != Ok("windows") {
        return Ok(());
    }
    windows_resources::configure_executable("openburseg-extractor", PNG, false)
}
