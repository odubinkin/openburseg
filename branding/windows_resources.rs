//! Shared build-time configuration for Windows executables.

use std::{env, fs, io, path::Path, process::Command};

/// Compile the Windows icon and set linker options for a Cargo binary.
/// - `binary` Cargo binary target that receives the resources.
/// - `png_path` Source artwork, encoded as a 64 by 64 PNG.
/// - `embed_png` Include the raw PNG as a separate resource for window icons.
/// Returns a resource preparation or compiler error.
pub fn configure_executable(binary: &str, png_path: &str, embed_png: bool) -> io::Result<()> {
    let out = env::var_os("OUT_DIR").expect("Cargo supplies OUT_DIR");
    let out = Path::new(&out);
    let png = fs::read(png_path)?;
    fs::write(out.join("openburseg.png"), &png)?;
    fs::write(out.join("openburseg.ico"), ico(&png))?;
    let script = if embed_png {
        "1 ICON \"openburseg.ico\"\n2 RCDATA \"openburseg.png\"\n"
    } else {
        "1 ICON \"openburseg.ico\"\n"
    };
    fs::write(out.join("openburseg.rc"), script)?;

    let msvc = env::var("CARGO_CFG_TARGET_ENV").as_deref() == Ok("msvc");
    let arch = env::var("CARGO_CFG_TARGET_ARCH").expect("Cargo supplies the target architecture");
    let (object, default_compiler, args) = if msvc {
        (
            "openburseg.res",
            "rc.exe".to_owned(),
            ["/nologo", "/fo", "openburseg.res", "openburseg.rc"],
        )
    } else {
        let arch = if arch == "x86" { "i686" } else { &arch };
        (
            "openburseg.o",
            format!("{arch}-w64-mingw32-windres"),
            ["-O", "coff", "openburseg.rc", "openburseg.o"],
        )
    };
    let compiler = env::var_os("OPENBURSEG_RC");
    let run =
        |program: &std::ffi::OsStr| Command::new(program).current_dir(out).args(args).status();
    let status = match compiler {
        Some(program) => run(&program),
        None => match run(default_compiler.as_ref()) {
            Err(error) if !msvc && error.kind() == io::ErrorKind::NotFound => {
                run("windres".as_ref())
            }
            result => result,
        },
    }
    .map_err(|error| {
        io::Error::other(format!("starting the Windows resource compiler: {error}"))
    })?;
    if !status.success() {
        return Err(io::Error::other(format!(
            "Windows resource compiler exited with {status}"
        )));
    }
    println!(
        "cargo:rustc-link-arg-bin={binary}={}",
        out.join(object).display()
    );
    /// Startup can exhaust the default Windows stack reserve.
    const STACK_RESERVE: usize = 16 * 1024 * 1024;
    if msvc {
        println!("cargo:rustc-link-arg-bin={binary}=/STACK:{STACK_RESERVE}");
    } else {
        println!("cargo:rustc-link-arg-bin={binary}=-Wl,--stack,{STACK_RESERVE}");
        if env::var("CARGO_CFG_TARGET_ABI").as_deref() == Ok("llvm") {
            // LLVM MinGW otherwise imports libunwind.dll from outside the package.
            println!("cargo:rustc-link-arg-bin={binary}=-static");
        }
    }
    Ok(())
}

/// Wrap the 64 by 64 PNG in a single-image Windows icon directory.
/// - `png` Encoded 64 by 64 icon.
/// Returns the ICO bytes used by the resource compiler.
fn ico(png: &[u8]) -> Vec<u8> {
    let mut ico = Vec::with_capacity(22 + png.len());
    // Reserved, icon type, and one image entry.
    ico.extend_from_slice(&[0, 0, 1, 0, 1, 0]);
    // Width, height, color count, reserved, color planes, and bit count.
    ico.extend_from_slice(&[64, 64, 0, 0, 1, 0, 32, 0]);
    ico.extend_from_slice(&(png.len() as u32).to_le_bytes());
    ico.extend_from_slice(&22u32.to_le_bytes());
    ico.extend_from_slice(png);
    ico
}
