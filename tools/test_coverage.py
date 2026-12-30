#!/usr/bin/env python3
"""Run the public or full test suite and report native Rust coverage."""

import argparse
from collections import defaultdict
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


def check_full_inputs():
    from pack_local import resources

    try:
        resources(ROOT / "assets")
    except (OSError, ValueError) as error:
        raise ValueError(
            f"Full suite requires a complete extracted assets/ pack: {error}. "
            "Run openburseg-extractor with your local ROM."
        ) from error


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


def exclusion_reasons(source):
    """Read line exclusions and their reachability arguments from Rust comments."""
    reasons = {}
    span = None
    for number, line in enumerate(source.read_text(encoding="utf-8").splitlines(), 1):
        _, marker, reason = line.partition("// coverage-exclude")
        if marker:
            if reason.startswith("-start: ") and span is None and reason[8:].strip():
                span = reason[8:].strip()
            elif reason == "-end" and span is not None:
                span = None
            elif reason.startswith(": ") and span is None and reason[2:].strip():
                reasons[number] = reason[2:].strip()
            else:
                raise ValueError(f"invalid coverage exclusion at {source}:{number}")
        elif span is not None:
            reasons[number] = span
    if span is not None:
        raise ValueError(f"unclosed coverage exclusion in {source}")
    return reasons


def source_line_hits(trace):
    """Read one count per source location, including across separate objects."""
    hits = defaultdict(dict)
    source = None
    for line in trace.splitlines():
        if line.startswith("SF:"):
            source = Path(line[3:])
            hits.setdefault(source, {})
        elif line.startswith("DA:"):
            number, count, *_ = line[3:].split(",")
            number = int(number)
            mapped = hits[source]
            mapped[number] = mapped.get(number, False) or int(count) > 0
    return hits


def line_totals(count, covered):
    return {
        "count": count,
        "covered": covered,
        "percent": 100 * covered / count if count else 0,
    }


def summarize_source_lines(data, trace):
    """Count each executable source line once and retain LLVM's original totals."""
    hits = source_line_hits(trace)
    exclusions = {}
    for source, mapped in hits.items():
        for number, reason in exclusion_reasons(source).items():
            if mapped.get(number):
                raise ValueError(f"covered line is marked unreachable at {source}:{number}")
            if number in mapped:
                exclusions.setdefault(source, {})[number] = reason

    summary = data["data"][0]
    data["llvm_line_totals"] = summary["totals"]["lines"]
    data["line_exclusions"] = [
        {"file": source.relative_to(ROOT).as_posix(), "line": number, "reason": reason}
        for source, lines in sorted(exclusions.items())
        for number, reason in sorted(lines.items())
    ]

    for file in summary["files"]:
        source = Path(file["filename"])
        mapped = hits.get(source, {})
        file["llvm_line_totals"] = file["summary"]["lines"]
        file["summary"]["lines"] = line_totals(
            len(mapped) - len(exclusions.get(source, {})), sum(mapped.values())
        )
    raw_count = sum(map(len, hits.values()))
    covered = sum(sum(mapped.values()) for mapped in hits.values())
    data["unadjusted_lines"] = line_totals(raw_count, covered)
    totals = line_totals(raw_count - len(data["line_exclusions"]), covered)
    summary["totals"]["lines"] = totals
    return totals


def write_report(output, profiles, objects, profdata, cov):
    merged = profiles / "tests.profdata"
    subprocess.run(
        [profdata, "merge", "-sparse", str(profiles), "-o", str(merged)],
        check=True,
    )
    first, *rest = sorted(objects)
    args = [first, *(f"--object={path}" for path in rest), f"--instr-profile={merged}"]
    args.extend(["--sources", str(ROOT / "src"), str(ROOT / "tools/source-check/src")])
    summary = subprocess.check_output([cov, "report", *args], text=True)
    data = json.loads(subprocess.check_output([cov, "export", "--summary-only", *args], text=True))
    trace = subprocess.check_output([cov, "export", "--format=lcov", *args], text=True)
    lines = summarize_source_lines(data, trace)
    excluded = len(data["line_exclusions"])
    result = (
        f"Native Rust line coverage: {lines['percent']:.4f}% "
        f"({lines['covered']}/{lines['count']}, {excluded} unreachable lines excluded)"
    )
    (output / "summary.txt").write_text(
        f"{result}\n\nOriginal LLVM summary (includes separate function instantiations):\n{summary}",
        encoding="utf-8",
    )
    (output / "summary.json").write_text(json.dumps(data) + "\n", encoding="utf-8")
    (output / "lines.lcov").write_text(trace, encoding="utf-8")
    print(result, flush=True)
    print(f"Coverage reports: {output}", flush=True)


def run_rust(mode, offline, force):
    host = rust_host()
    profdata, cov = llvm_tools(host)
    output = COVERAGE / mode
    output.mkdir(parents=True, exist_ok=True)
    for filename in ("summary.txt", "summary.json", "lines.lcov"):
        (output / filename).unlink(missing_ok=True)

    flags = [
        "--locked", "--all-features", "--target", host,
        "-p", "openburseg", "-p", "openburseg-source-check",
    ]
    if offline:
        flags.append("--offline")
    env = os.environ.copy()
    if mode == "public":
        env["OPENBURSEG_SKIP_ASSET_TESTS"] = "1"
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


def verify_web_inventory(directory):
    expected = {
        "LICENSE", "THIRD_PARTY_NOTICES.md", "audio-worklet.js", "index.html",
        "licenses/Additional.txt", "licenses/Additional-continued.txt", "licenses/MIT.txt",
        "licenses/Math.txt",
        "mq_js_bundle.js", "openburseg-icon.png", "openburseg.wasm", "pack-picker.js",
    }
    inventory = {path.relative_to(directory).as_posix()
                 for path in directory.rglob("*") if path.is_file()}
    if inventory != expected:
        raise ValueError(f"Unexpected browser distribution inventory: {inventory ^ expected}")


def run_browser(mode):
    env = os.environ.copy()
    env.setdefault("PLAYWRIGHT_BROWSERS_PATH", str(ROOT / "target/web-smoke/browsers"))
    with TemporaryDirectory(prefix="browser-", dir=COVERAGE / mode) as directory:
        env.update(TMPDIR=directory, TMP=directory, TEMP=directory)
        work = Path(directory)
        dist = work / "distribution"
        build = [sys.executable, "tools/build_web.py", "--output"]
        subprocess.run([*build, str(dist)], check=True)
        verify_web_inventory(dist)
        if mode == "public":
            repeated = work / "repeat"
            repeated.mkdir()
            subprocess.run([*build, str(repeated)], check=True)
            verify_web_inventory(repeated)
            stale = work / "stale"
            stale.mkdir()
            marker = stale / "assets.pack"
            invented = b"stale package sentinel"
            marker.write_bytes(invented)
            rejected = subprocess.run([*build, str(stale)], capture_output=True, text=True)
            if (rejected.returncode != 2 or "new or empty directory" not in rejected.stderr
                    or set(stale.iterdir()) != {marker} or marker.read_bytes() != invented):
                raise ValueError("Web build failed to reject and preserve a stale pack destination.")
            print("PASS: both web inventories are data-free and a stale pack destination was preserved.")
        oversized = work / "oversized.pack"
        with oversized.open("xb") as file:
            file.truncate((32 << 20) + 1)
        smoke = ["node", "tools/smoke_web.cjs", str(dist), str(oversized)]
        if mode == "full":
            local_pack = work / "assets.pack"
            subprocess.run([sys.executable, "tools/pack_local.py", "--output", str(local_pack),
                            "--web-root", str(dist)], check=True)
            smoke.append(str(local_pack))
        subprocess.run(smoke, env=env, check=True)


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("mode", choices=("public", "full"))
    parser.add_argument("--offline", action="store_true", help="Use only locally cached Cargo dependencies.")
    parser.add_argument("--force", action="store_true",
                        help="For full, skip the asset check and continue through failures in covered packages.")
    parser.add_argument("--browser", action="store_true",
                        help="Run the data-free browser checks with the public suite.")
    args = parser.parse_args()
    if args.force and args.mode != "full":
        parser.error("--force requires full mode")
    os.chdir(ROOT)
    try:
        subprocess.run([sys.executable, "-B", "tools/provenance.py", "public"], check=True)
        subprocess.run([sys.executable, "-B", "-m", "unittest", "discover", "-s", "tools",
                        "-p", "test_provenance.py"], check=True)
        if args.mode == "full" and not args.force:
            check_full_inputs()
        run_rust(args.mode, args.offline, args.force)
        if args.mode == "full" or args.browser:
            run_browser(args.mode)
    except (OSError, ValueError, subprocess.CalledProcessError) as error:
        parser.exit(1, f"Test run failed: {error}\n")


if __name__ == "__main__":
    main()
