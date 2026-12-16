#!/usr/bin/env python3
"""Verify extracted local resources and pack them outside the web distribution."""

import argparse
import hashlib
from pathlib import Path
import stat
import struct

ROOT = Path(__file__).resolve().parents[1]
WEB_ROOT = ROOT / "target" / "web"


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
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--assets", type=Path, default=ROOT / "assets")
    parser.add_argument("--output", type=Path, default=ROOT / "target/local-assets/assets.pack")
    parser.add_argument("--web-root", type=Path, default=WEB_ROOT,
                        help="a custom web distribution root to keep separate from the pack")
    args = parser.parse_args()
    output = args.output.resolve()
    if any(output.is_relative_to(root.resolve()) for root in (WEB_ROOT, args.web_root)):
        parser.error("the local pack must be outside the web distribution")
    try:
        archive = pack(resources(args.assets))
        output.parent.mkdir(parents=True, exist_ok=True)
        with output.open("xb") as destination:
            destination.write(archive)
    except (OSError, ValueError) as error:
        parser.error(str(error))
    print(f"Wrote local pack to {output}")


if __name__ == "__main__":
    main()
