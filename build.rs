//! Build platform resources for graphical executables.

use std::{env, io};

#[path = "branding/windows_resources.rs"]
mod windows_resources;

/// Compile the Windows resources when Cargo builds the graphical package.
/// Returns a resource preparation or compiler error if the icon cannot be linked.
fn main() -> io::Result<()> {
    /// Approved source artwork for the application icon.
    const PNG: &str = "branding/openburseg-icon.png";
    println!("cargo:rerun-if-changed={PNG}");
    println!("cargo:rerun-if-env-changed=OPENBURSEG_RC");
    if env::var("CARGO_CFG_TARGET_OS").as_deref() == Ok("macos")
        && env::var_os("CARGO_FEATURE_GRAPHICAL").is_some()
    {
        let source = "src/bin/host/window.m";
        println!("cargo:rerun-if-changed={source}");
        cc::Build::new()
            .file(source)
            .flag("-fobjc-arc")
            .compile("obs_window");
        println!("cargo:rustc-link-lib=framework=AppKit");
    }
    if env::var("CARGO_CFG_TARGET_OS").as_deref() != Ok("windows")
        || env::var_os("CARGO_FEATURE_GRAPHICAL").is_none()
    {
        return Ok(());
    }

    windows_resources::configure_executable("openburseg", PNG, true)
}
