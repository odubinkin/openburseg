#!/usr/bin/env python3
"""Build the data-free browser distribution in a new or empty directory."""
import argparse
from hashlib import sha256
import json
import os
from pathlib import Path
import shutil
import stat
import subprocess
import sys
from tempfile import TemporaryDirectory

ROOT = Path(__file__).resolve().parents[1]
# Load the repository guard without creating tracked Python cache files.
sys.dont_write_bytecode = True
sys.path.insert(0, str(ROOT / "tools"))
from cargo_guard import GIB, CargoGuard, GuardError, Policy

MIB = GIB // 1024
NOTICES = ("LICENSE", "THIRD_PARTY_NOTICES.md", "licenses/MIT.txt",
           "licenses/Additional.txt", "licenses/Additional-continued.txt", "licenses/Math.txt")


def require_empty(output):
    try:
        mode = output.lstat().st_mode
    except FileNotFoundError:
        return
    if not stat.S_ISDIR(mode) or any(output.iterdir()):
        raise GuardError(f"Web output must be a new or empty directory: {output}")


def write_web_file(directory, name, content, fingerprint):
    if fingerprint:
        stem, suffix = os.path.splitext(name)
        name = f"{stem}.{sha256(content).hexdigest()}{suffix}"
    (directory / name).write_bytes(content)
    return name


def main():
    p = argparse.ArgumentParser(description=__doc__)
    p.add_argument("--output", type=Path, default=ROOT / "target" / "web")
    p.add_argument("--debug", action="store_true", help="package the debug build")
    p.add_argument("--fingerprint", action="store_true",
                   help="include content hashes in JavaScript and WASM filenames")
    # Hosted CI runners have a smaller, disposable job disk.
    default_reserve = (2 * GIB if os.environ.get("RUNNER_ENVIRONMENT") == "github-hosted"
                       else Policy().reserve_bytes)
    p.add_argument("--disk-reserve-mib", type=int, default=default_reserve // MIB,
                   help="minimum free disk space in MiB (default: %(default)s)")
    args = p.parse_args()
    if args.disk_reserve_mib < 0:
        p.error("--disk-reserve-mib must be non-negative")
    profile = "debug" if args.debug else "release"
    target = "wasm32-unknown-unknown"
    build = ["build", "--locked", "--offline", "-p", "openburseg", "--features", "graphical",
             "--bin", "openburseg", "--target", target]
    if not args.debug:
        build.append("--release")

    def package(cache, env):
        metadata = json.loads(subprocess.check_output(
            ["cargo", "metadata", "--locked", "--offline", "--format-version", "1", "--all-features",
             "--filter-platform", target],
            cwd=ROOT, env=env, text=True))
        if Path(metadata["target_directory"]).resolve() != cache:
            raise GuardError("WASM build target directory differs from guarded cache")
        packages = {p["name"]: Path(p["manifest_path"]).parent for p in metadata["packages"]}
        # Use the exact loader of the resolved miniquad dependency.
        gl = (packages["miniquad"] / "js" / "gl.js").read_bytes()
        binary = cache / target / profile / "openburseg.wasm"
        args.output.parent.mkdir(parents=True, exist_ok=True)
        with TemporaryDirectory(prefix=".web-build-", dir=args.output.parent) as directory:
            staging = Path(directory) / "distribution"
            (staging / "licenses").mkdir(parents=True)
            web = ROOT / "web"
            wasm = write_web_file(staging, "openburseg.wasm", binary.read_bytes(),
                                  args.fingerprint)
            worklet = write_web_file(staging, "audio-worklet.js",
                                     (web / "audio-worklet.js").read_bytes(), args.fingerprint)
            audio = (web / "audio.js").read_bytes().replace(b'"audio-worklet.js"',
                                                           f'"{worklet}"'.encode())
            gamepad = (web / "gamepad.js").read_bytes()
            network = (web / "network.js").read_bytes()
            loader = write_web_file(staging, "mq_js_bundle.js",
                                    b"\n;\n".join([gl, audio, gamepad, network]),
                                    args.fingerprint)
            picker = write_web_file(staging, "pack-picker.js", (web / "pack-picker.js").read_bytes(),
                                    args.fingerprint)
            index = (web / "index.html").read_text(encoding="utf-8")
            for original, packaged in (("openburseg.wasm", wasm),
                                       ("mq_js_bundle.js", loader), ("pack-picker.js", picker)):
                index = index.replace(f'"{original}"', f'"{packaged}"', 1)
            (staging / "index.html").write_text(index, encoding="utf-8")
            shutil.copyfile(ROOT / "branding" / "openburseg-icon.png",
                            staging / "openburseg-icon.png")
            for notice in NOTICES:
                shutil.copyfile(ROOT / notice, staging / notice)
            require_empty(args.output)
            staging.rename(args.output)
        print(f"Packaged the data-free browser build in {args.output}")

    # Packaging consumes the artifact before the guard can evict the cache.
    try:
        require_empty(args.output)
        policy = Policy(reserve_bytes=args.disk_reserve_mib * MIB)
        code = CargoGuard(policy=policy).run(build, after_success=package)
    except (GuardError, OSError) as error:
        p.error(str(error))
    if code:
        raise SystemExit(code)


if __name__ == "__main__":
    main()
