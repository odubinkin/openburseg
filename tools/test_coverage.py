#!/usr/bin/env python3
"""Run the public or full test suite and report native Rust coverage."""

import argparse
import json
import os
from pathlib import Path
import shutil
import subprocess
import sys
from tempfile import TemporaryDirectory


ROOT = Path(__file__).resolve().parents[1]
COVERAGE = ROOT / "target" / "coverage"
MAC_AUDIO_TEST = "audio_output::platform::tests::audioqueue_processes_silent_buffers_and_closes"
DEFAULT_TEST_ROM = Path("rom/Dune II - The Battle for Arrakis (Europe).md")


def check_full_inputs():
    from build_web import resources

    try:
        resources(ROOT / "assets")
    except (OSError, ValueError) as error:
        raise ValueError(
            f"Full suite requires a complete extracted assets/ pack: {error}. "
            "Run openburseg-extractor with your local ROM."
        ) from error

    rom = ROOT / os.environ.get("OPENBURSEG_TEST_ROM", DEFAULT_TEST_ROM)
    if not rom.is_file():
        raise ValueError(
            f"Full suite requires the stock ROM: {rom}. Set OPENBURSEG_TEST_ROM to its path."
        )


def rust_host():
    version = subprocess.check_output(["rustc", "-vV"], text=True)
    return next(line.removeprefix("host: ") for line in version.splitlines() if line.startswith("host: "))


def llvm_tools(host):
    sysroot = Path(subprocess.check_output(["rustc", "--print", "sysroot"], text=True).strip())
    tool_dir = sysroot / "lib" / "rustlib" / host / "bin"
    commands = []
    for name in ("llvm-profdata", "llvm-cov"):
        variable = name.upper().replace("-", "_")
        bundled = tool_dir / (name + (".exe" if sys.platform == "win32" else ""))
        command = os.environ.get(variable) or (str(bundled) if bundled.is_file() else shutil.which(name))
        if not command:
            raise ValueError(f"{name} is missing. Run rustup component add llvm-tools-preview.")
        commands.append(command)
    return commands


def cargo_executables(args, env):
    """Collect the executables Cargo actually built, including cached ones."""
    objects = set()
    command = ["cargo", *args, "--message-format=json-render-diagnostics"]
    with subprocess.Popen(command, stdout=subprocess.PIPE, text=True, env=env) as cargo:
        for line in cargo.stdout:
            if not line.startswith("{"):
                print(line, end="", flush=True)
                continue
            message = json.loads(line)
            if message["reason"] == "compiler-message":
                rendered = message["message"].get("rendered")
                if rendered:
                    print(rendered, file=sys.stderr, end="")
            if message["reason"] == "compiler-artifact" and message["executable"]:
                objects.add(message["executable"])
        if cargo.wait():
            raise subprocess.CalledProcessError(cargo.returncode, command)
    return objects


def write_report(output, profiles, objects, profdata, cov):
    merged = profiles / "tests.profdata"
    subprocess.run(
        [profdata, "merge", "-sparse", str(profiles), "-o", str(merged)],
        check=True,
    )
    first, *rest = sorted(objects)
    args = [first, *(f"--object={path}" for path in rest), f"--instr-profile={merged}"]
    args.extend(["--sources", str(ROOT / "src"), str(ROOT / "extractor/src"), str(ROOT / "tools/source-check/src")])
    summary = subprocess.check_output([cov, "report", *args], text=True)
    data = subprocess.check_output([cov, "export", "--summary-only", *args], text=True)
    trace = subprocess.check_output([cov, "export", "--format=lcov", *args], text=True)
    lines = json.loads(data)["data"][0]["totals"]["lines"]
    (output / "summary.txt").write_text(summary, encoding="utf-8")
    (output / "summary.json").write_text(data, encoding="utf-8")
    (output / "lines.lcov").write_text(trace, encoding="utf-8")
    print(f"Native Rust line coverage: {lines['percent']:.2f}% ({lines['covered']}/{lines['count']})", flush=True)
    print(f"Coverage reports: {output}", flush=True)


def run_rust(mode, offline, force):
    host = rust_host()
    profdata, cov = llvm_tools(host)
    output = COVERAGE / mode
    output.mkdir(parents=True, exist_ok=True)
    for filename in ("summary.txt", "summary.json", "lines.lcov"):
        (output / filename).unlink(missing_ok=True)

    flags = ["--locked", "--workspace", "--all-features", "--target", host]
    if offline:
        flags.append("--offline")
    env = os.environ.copy()
    encoded = env.get("CARGO_ENCODED_RUSTFLAGS")
    if encoded is None:
        encoded = "\x1f".join(env.get("RUSTFLAGS", "").split())
    env["CARGO_ENCODED_RUSTFLAGS"] = "\x1f".join(filter(None, (encoded, "-Cinstrument-coverage")))
    env["CARGO_TARGET_DIR"] = str(COVERAGE / "cargo")

    with TemporaryDirectory(prefix="profiles-", dir=output) as directory:
        profiles = Path(directory)
        env["LLVM_PROFILE_FILE"] = str(profiles / "%m-%p.profraw")
        # Include the normal binaries so untested entry points appear in the report.
        objects = cargo_executables(["build", *flags, "--bins"], env)
        tests = ["test", *flags]
        objects.update(cargo_executables([*tests, "--no-run"], env))
        if force:
            tests.append("--no-fail-fast")
        if mode == "full":
            tests.extend(["--", "--include-ignored"])
        subprocess.run(["cargo", *tests], env=env, check=True)
        if mode == "public" and sys.platform == "darwin":
            # This ignored test needs an audio device, but uses only synthetic data.
            audio = ["test", "--locked", "-p", "openburseg", "--all-features", "--bin", "openburseg", "--target", host]
            if offline:
                audio.append("--offline")
            subprocess.run(["cargo", *audio, "--", "--ignored", "--exact", MAC_AUDIO_TEST], env=env, check=True)
        write_report(output, profiles, objects, profdata, cov)


def run_browser():
    subprocess.run([sys.executable, "tools/build_web.py"], check=True)
    env = os.environ.copy()
    env.setdefault("PLAYWRIGHT_BROWSERS_PATH", str(ROOT / "target/web-smoke/browsers"))
    with TemporaryDirectory(prefix="browser-", dir=COVERAGE / "full") as directory:
        env.update(TMPDIR=directory, TMP=directory, TEMP=directory)
        subprocess.run(["node", "tools/smoke_web.cjs"], env=env, check=True)


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("mode", choices=("public", "full"))
    parser.add_argument("--offline", action="store_true", help="Use only locally cached Cargo dependencies.")
    parser.add_argument("--force", action="store_true",
                        help="For full, skip the game data check and run all Rust test targets despite failures.")
    args = parser.parse_args()
    if args.force and args.mode != "full":
        parser.error("--force requires full mode")
    os.chdir(ROOT)
    try:
        if args.mode == "full" and not args.force:
            check_full_inputs()
        run_rust(args.mode, args.offline, args.force)
        if args.mode == "full":
            run_browser()
    except (OSError, ValueError, subprocess.CalledProcessError) as error:
        parser.exit(1, f"Test run failed: {error}\n")


if __name__ == "__main__":
    main()
