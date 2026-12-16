#!/usr/bin/env python3
"""Build the local browser distribution from verified named assets.

The default output under target/ is ignored by Git. Keep custom output
there too. The build contains game data in assets.pack and the miniquad
loader in mq_js_bundle.js. See LEGAL.md before sharing any output.
"""
import argparse
import hashlib
import json
from pathlib import Path
import shutil
import stat
import struct
import subprocess
import sys

ROOT = Path(__file__).resolve().parents[1]
# Load the repository guard without creating tracked Python cache files.
sys.dont_write_bytecode = True
sys.path.insert(0, str(ROOT / "tools"))
from cargo_guard import CargoGuard, GuardError
MAX_RESOURCE = 1 << 20
MAX_BUNDLE = 32 << 20


def resources(root: Path):
    manifest = (root / "asset-manifest.tsv").read_text(encoding="utf-8").splitlines()
    if len(manifest) < 2 or manifest[0] != "asset\tbytes\tsha256":
        raise ValueError("invalid asset manifest")
    marker = (root / "asset-format.txt").read_bytes()
    if marker != b"DUNE2-ASSETS 8\n":
        raise ValueError("unsupported asset pack version")
    entries = {"asset-format.txt": marker}
    for row in manifest[1:]:
        name, size, digest = row.split("\t", 2)
        if (not name or any(p in ("", ".", "..") for p in name.split("/"))
                or any(c in name for c in ("\\", ":", "\x00"))
                or name in entries):
            raise ValueError(f"invalid or duplicate resource name: {name}")
        path = root / name
        if not path.resolve().is_relative_to(root.resolve()) or not stat.S_ISREG(path.stat().st_mode):
            raise ValueError(f"invalid resource file: {name}")
        declared = int(size)
        if not 0 <= declared <= MAX_RESOURCE:
            raise ValueError(f"invalid resource size: {name}")
        with path.open("rb") as f:
            payload = f.read(MAX_RESOURCE + 1)
        if len(payload) != declared or hashlib.sha256(payload).hexdigest() != digest:
            raise ValueError(f"resource does not match manifest: {name}")
        entries[name] = payload
    return entries


def pack(entries):
    if not 0 < len(entries) <= 8192:
        raise ValueError("invalid resource count")
    out = bytearray(b"D2PACK1\0" + struct.pack("<I", len(entries)))
    for name, payload in sorted(entries.items()):
        key = name.encode("utf-8")
        if not 0 < len(key) <= 512 or len(payload) > MAX_RESOURCE:
            raise ValueError(f"resource outside bundle bounds: {name}")
        out += struct.pack("<HI", len(key), len(payload)) + key + payload
        if len(out) > MAX_BUNDLE:
            raise ValueError("bundle exceeds size limit")
    return out


def main():
    p = argparse.ArgumentParser(description=__doc__)
    p.add_argument("--assets", type=Path, default=ROOT / "assets")
    p.add_argument("--output", type=Path, default=ROOT / "target" / "web")
    p.add_argument("--debug", action="store_true", help="package the debug build")
    args = p.parse_args()
    try:
        entries = resources(args.assets)
    except FileNotFoundError as error:
        p.error(f"missing asset: {error.filename}. Run openburseg-extractor with your local "
                "ROM and a new or empty output directory.")
    except ValueError as error:
        p.error(str(error))
    archive = pack(entries)
    profile = "debug" if args.debug else "release"
    build = ["build", "--locked", "--offline", "-p", "openburseg", "--features", "graphical",
             "--bin", "openburseg", "--target", "wasm32-unknown-unknown"]
    if not args.debug:
        build.append("--release")
    def package(cache, env):
        metadata = json.loads(subprocess.check_output(
            ["cargo", "metadata", "--offline", "--format-version", "1", "--all-features"],
            cwd=ROOT, env=env, text=True))
        if Path(metadata["target_directory"]).resolve() != cache:
            raise GuardError("WASM build target directory differs from guarded cache")
        packages = {p["name"]: Path(p["manifest_path"]).parent for p in metadata["packages"]}
        # Use the exact loader of the resolved miniquad dependency.
        gl = (packages["miniquad"] / "js" / "gl.js").read_bytes()
        binary = cache / "wasm32-unknown-unknown" / profile / "openburseg.wasm"
        args.output.mkdir(parents=True, exist_ok=True)
        shutil.copyfile(binary, args.output / "openburseg.wasm")
        web_audio = (ROOT / "web" / "audio.js").read_bytes()
        (args.output / "mq_js_bundle.js").write_bytes(gl + b"\n;\n" + web_audio)
        for name in ("index.html", "audio-worklet.js"):
            shutil.copyfile(ROOT / "web" / name, args.output / name)
        (args.output / "licenses").mkdir(exist_ok=True)
        for notice in ("LICENSE", "THIRD_PARTY_NOTICES.md", "licenses/MIT.txt",
                       "licenses/Additional.txt", "licenses/Math.txt"):
            shutil.copyfile(ROOT / notice, args.output / notice)
        (args.output / "assets.pack").write_bytes(archive)
        print(f"Packaged {len(entries)} named assets ({len(archive):,} bytes) to {args.output}")
        print(f"Serve locally: python3 -m http.server --bind 127.0.0.1 --directory '{args.output}' 8000")

    # Packaging consumes the artifact before the guard can evict the cache.
    try:
        code = CargoGuard().run(build, after_success=package)
    except GuardError as error:
        p.error(str(error))
    if code:
        raise SystemExit(code)


if __name__ == "__main__":
    main()
