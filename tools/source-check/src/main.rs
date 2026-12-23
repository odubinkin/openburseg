//! Check the size of project files and the Rustdoc contract of production source.

mod documentation;
mod modules;

use std::{
    collections::BTreeMap,
    env,
    ffi::OsString,
    fs, io,
    path::{Path, PathBuf},
    process::{Command, ExitCode},
};

/// Maximum number of physical lines in a project file.
const LINE_LIMIT: usize = 1000;

/// Run the project source checks and print every violation with its location.
///
/// Returns success only when the file inventory and all checks succeed.
fn main() -> ExitCode {
    run(Path::new(env!("CARGO_MANIFEST_DIR")))
}

/// Run the checker using the repository that contains the supplied directory.
///
/// - `directory` The starting directory for Git worktree discovery.
///
/// Returns an exit code reflecting the inventory and source checks.
fn run(directory: &Path) -> ExitCode {
    match check_project(directory) {
        Ok(true) => ExitCode::SUCCESS,
        Ok(false) => ExitCode::FAILURE,
        Err(error) => {
            eprintln!("source-check: {error}");
            ExitCode::FAILURE
        }
    }
}

/// Resolve the Git root and check all regular files in the project inventory.
///
/// - `directory` The starting directory for Git worktree discovery.
///
/// Returns whether the checks passed, or an error if the inventory could not be read.
fn check_project(directory: &Path) -> io::Result<bool> {
    let root = repository_root(directory)?;
    let paths = project_files(&root)?;
    check_files(&root, &paths)
}

/// Validate the candidate project files under a known checkout root.
///
/// - `root` The directory containing the project files.
/// - `paths` Repository-relative candidate paths.
///
/// Returns whether the candidate files meet the size and documentation requirements.
fn check_files(root: &Path, paths: &[PathBuf]) -> io::Result<bool> {
    let mut rust = BTreeMap::new();
    let mut violations = 0;

    for path in paths {
        let absolute = root.join(path);
        let metadata = match fs::symlink_metadata(&absolute) {
            Ok(metadata) => metadata,
            Err(error) if error.kind() == io::ErrorKind::NotFound => continue,
            Err(error) => return Err(error),
        };
        if !metadata.is_file() {
            continue;
        }
        let bytes = fs::read(&absolute)?;
        let lines = line_count(&bytes);
        // Cargo generates the root lockfile and requires a single workspace file.
        if lines > LINE_LIMIT && path != Path::new("Cargo.lock") {
            eprintln!("{}: {lines} lines (limit {LINE_LIMIT})", path.display());
            violations += 1;
        }
        if path.extension().is_some_and(|extension| extension == "rs") {
            match parse_rust(&bytes) {
                Ok(file) => {
                    rust.insert(path.clone(), file);
                }
                Err(error) => {
                    eprintln!("{}: {error}", path.display());
                    violations += 1;
                }
            }
        }
    }

    let test_only = modules::test_only_sources(root, &rust);
    for (path, file) in &rust {
        if !test_only.contains(path) {
            violations += documentation::check_file(path, file);
        }
    }
    if violations > 0 {
        eprintln!("source-check: {violations} violation(s)");
    } else {
        println!(
            "source-check: {} project paths, {} production Rust files, {} test-only Rust files",
            paths.len(),
            rust.len() - test_only.len(),
            test_only.len()
        );
    }
    Ok(violations == 0)
}

/// Find the Git worktree containing the supplied directory.
///
/// - `directory` The starting directory for Git worktree discovery.
///
/// Returns the absolute root of that worktree.
fn repository_root(directory: &Path) -> io::Result<PathBuf> {
    let bytes = git(directory, &["rev-parse", "--show-toplevel"])?;
    let root = bytes.strip_suffix(b"\n").unwrap_or(&bytes);
    Ok(PathBuf::from(os_string(root)?))
}

/// List tracked and non-ignored untracked files, including staged additions.
///
/// - `root` is the Git worktree to inspect.
///
/// Returns repository-relative paths with duplicates removed by Git.
fn project_files(root: &Path) -> io::Result<Vec<PathBuf>> {
    let output = git(
        root,
        &[
            "ls-files",
            "-z",
            "--cached",
            "--others",
            "--exclude-standard",
            "--deduplicate",
        ],
    )?;
    output
        .split(|byte| *byte == 0)
        .filter(|path| !path.is_empty())
        .map(|path| os_string(path).map(PathBuf::from))
        .collect()
}

/// Run a Git query and save its binary-safe output.
///
/// - `directory` is the working directory of the child process.
/// - `arguments` contains the Git subcommand and its options.
///
/// Returns Git's stdout or an I/O error with its diagnostic.
fn git(directory: &Path, arguments: &[&str]) -> io::Result<Vec<u8>> {
    let output = Command::new("git")
        .current_dir(directory)
        .args(arguments)
        .output()?;
    if !output.status.success() {
        return Err(io::Error::other(
            String::from_utf8_lossy(&output.stderr).into_owned(),
        ));
    }
    Ok(output.stdout)
}

/// Convert a Git path to an operating-system string without losing Unix path bytes.
///
/// - `path` contains a single raw path from Git's output.
///
/// Returns the native path, or an error if the platform requires UTF-8.
fn os_string(path: &[u8]) -> io::Result<OsString> {
    #[cfg(unix)]
    {
        use std::os::unix::ffi::OsStrExt;
        Ok(std::ffi::OsStr::from_bytes(path).to_owned())
    }
    #[cfg(not(unix))]
    {
        std::str::from_utf8(path)
            .map(OsString::from)
            .map_err(io::Error::other)
    }
}

/// Count newline-delimited physical lines, including an unterminated last line.
///
/// - `bytes` contains the file as stored in the worktree.
///
/// Returns zero for an empty file and one line for each newline terminator or final line.
fn line_count(bytes: &[u8]) -> usize {
    bytes.iter().filter(|byte| **byte == b'\n').count()
        + usize::from(bytes.last().is_some_and(|byte| *byte != b'\n'))
}

/// Decode a Rust source file and parse its syntax and documentation attributes.
///
/// - `bytes` contains the complete Rust file in UTF-8.
///
/// Returns the parsed file or an error with the source position.
fn parse_rust(bytes: &[u8]) -> Result<syn::File, String> {
    let source = std::str::from_utf8(bytes).map_err(|error| error.to_string())?;
    syn::parse_file(source).map_err(|error| {
        let position = error.span().start();
        format!("{}:{}: {error}", position.line, position.column + 1)
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    struct Scratch(PathBuf);

    impl Scratch {
        fn new(label: &str) -> Self {
            let target = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../target");
            fs::create_dir_all(&target).unwrap();
            let scratch = Self(target.join(format!("source-check-{label}-{}", std::process::id())));
            fs::create_dir(&scratch.0).unwrap();
            scratch
        }
    }

    impl Drop for Scratch {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.0);
        }
    }

    #[test]
    fn counts_exact_limits_and_missing_trailing_newline() {
        assert_eq!(line_count(b""), 0);
        assert_eq!(line_count(b"\r\na"), 2);
        assert_eq!(line_count(&b"x\n".repeat(LINE_LIMIT)), LINE_LIMIT);
        let mut oversized = b"x\n".repeat(LINE_LIMIT);
        oversized.push(b'x');
        assert_eq!(line_count(&oversized), LINE_LIMIT + 1);
    }

    #[test]
    fn checks_the_real_inventory_and_reports_failed_git_queries() {
        let root = repository_root(Path::new(env!("CARGO_MANIFEST_DIR"))).unwrap();
        assert!(project_files(&root)
            .unwrap()
            .contains(&PathBuf::from("Cargo.toml")));
        assert_eq!(main(), ExitCode::SUCCESS);
        assert!(git(
            &root,
            &["rev-parse", "--verify", "refs/source-check/no-such-ref"]
        )
        .is_err());
    }

    #[test]
    fn ignores_missing_paths_and_rejects_oversized_or_invalid_source() {
        let scratch = Scratch::new("cases");
        fs::create_dir(scratch.0.join("directory")).unwrap();
        fs::write(scratch.0.join("valid.rs"), b"//! Valid fixture.").unwrap();
        let valid = ["valid.rs", "missing.rs", "directory"].map(PathBuf::from);
        assert!(check_files(&scratch.0, &valid).unwrap());

        for (filename, bytes) in [
            ("oversized.txt", b"x\n".repeat(LINE_LIMIT + 1)),
            ("invalid-utf8.rs", b"\xff".to_vec()),
            ("invalid-syntax.rs", b"//! Syntax error.\nfn {".to_vec()),
            ("undocumented.rs", b"pub fn undocumented() {}".to_vec()),
        ] {
            fs::write(scratch.0.join(filename), bytes).unwrap();
            let files = [PathBuf::from(filename)];
            assert!(!check_files(&scratch.0, &files).unwrap(), "{filename}");
        }
    }

    #[test]
    fn exempts_only_the_root_cargo_lock_from_the_line_limit() {
        let scratch = Scratch::new("lockfile");
        let oversized = b"x\n".repeat(LINE_LIMIT + 1);
        fs::write(scratch.0.join("Cargo.lock"), &oversized).unwrap();
        assert!(check_files(&scratch.0, &[PathBuf::from("Cargo.lock")]).unwrap());

        fs::create_dir(scratch.0.join("nested")).unwrap();
        fs::write(scratch.0.join("nested/Cargo.lock"), oversized).unwrap();
        assert!(!check_files(&scratch.0, &[PathBuf::from("nested/Cargo.lock")]).unwrap());
    }

    #[test]
    fn source_checker_exit_status_distinguishes_success_and_both_failure_paths() {
        let scratch = Scratch::new("exit");
        git(&scratch.0, &["init", "--quiet"]).unwrap();
        fs::write(
            scratch.0.join("valid.rs"),
            b"//! Generated source-check exit fixture.",
        )
        .unwrap();
        assert_eq!(run(&scratch.0), ExitCode::SUCCESS);

        fs::write(scratch.0.join("missing-doc.rs"), b"pub fn no_docs() {}").unwrap();
        assert_eq!(run(&scratch.0), ExitCode::FAILURE);
        assert_eq!(run(&scratch.0.join("missing")), ExitCode::FAILURE);
        assert!(project_files(&scratch.0.join("missing")).is_err());
        assert!(check_files(&scratch.0, &[PathBuf::from("valid.rs/child")]).is_err());
    }
}
