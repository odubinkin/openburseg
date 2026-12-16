#!/usr/bin/env python3
"""Build a local desktop distribution with the OpenBurseg application icon."""

import argparse
import json
from pathlib import Path
import plistlib
import shutil
import subprocess
import sys
from tempfile import TemporaryDirectory

ROOT = Path(__file__).resolve().parents[1]
BRANDING = ROOT / "branding"
ICON = BRANDING / "openburseg-icon.png"
OUTPUT_NAMES = {"macos": "OpenBurseg.app", "windows": "OpenBurseg-windows",
                "linux": "OpenBurseg-linux"}


def desktop_platform(target):
    if target:
        parts = target.split("-")
        for system, platform in (("darwin", "macos"), ("windows", "windows"), ("linux", "linux")):
            if system in parts:
                return platform
        raise ValueError(f"Unsupported desktop target: {target}")
    if sys.platform.startswith("linux"):
        return "linux"
    return {"darwin": "macos", "win32": "windows"}[sys.platform]


def build_executable(target):
    command = ["cargo", "build", "--locked", "--offline", "--release", "-p", "openburseg",
               "--features", "graphical", "--bin", "openburseg",
               "--message-format=json-render-diagnostics"]
    if target:
        command.extend(("--target", target))
    result = subprocess.run(command, cwd=ROOT, check=True, stdout=subprocess.PIPE, text=True)
    for line in result.stdout.splitlines():
        message = json.loads(line)
        if (message.get("reason") == "compiler-artifact" and message.get("executable")
                and message["target"]["name"] == "openburseg" and "bin" in message["target"]["kind"]):
            return Path(message["executable"])
    raise ValueError("Cargo did not report the OpenBurseg executable")


def copy_notices(output):
    output.mkdir(parents=True, exist_ok=True)
    for name in ("LICENSE", "THIRD_PARTY_NOTICES.md"):
        shutil.copyfile(ROOT / name, output / name)
    shutil.copytree(ROOT / "licenses", output / "licenses")


def macos_bundle(bundle, executable):
    contents = bundle / "Contents"
    binaries = contents / "MacOS"
    resources = contents / "Resources"
    binaries.mkdir(parents=True)
    resources.mkdir()
    shutil.copy2(executable, binaries / "openburseg")
    shutil.copyfile(ICON, resources / ICON.name)
    copy_notices(resources)

    metadata = json.loads(subprocess.check_output(
        ["cargo", "metadata", "--no-deps", "--locked", "--offline", "--format-version", "1"],
        cwd=ROOT, text=True))
    version = next(package["version"] for package in metadata["packages"]
                   if package["name"] == "openburseg")
    with (contents / "Info.plist").open("wb") as plist:
        plistlib.dump({
            "CFBundleDisplayName": "OpenBurseg",
            "CFBundleExecutable": "openburseg",
            "CFBundleIconFile": "OpenBurseg.icns",
            "CFBundleIdentifier": "org.openburseg.OpenBurseg",
            "CFBundleName": "OpenBurseg",
            "CFBundlePackageType": "APPL",
            "CFBundleShortVersionString": version,
            "CFBundleVersion": version,
            "NSHighResolutionCapable": True,
        }, plist)

    iconset = bundle.with_suffix(".iconset")
    iconset.mkdir()
    for size in (16, 32, 128, 256, 512):
        for scale, suffix in ((1, ""), (2, "@2x")):
            pixels = str(size * scale)
            output = iconset / f"icon_{size}x{size}{suffix}.png"
            subprocess.run(["sips", "-z", pixels, pixels, str(ICON), "--out", str(output)],
                           check=True, stdout=subprocess.DEVNULL)
    subprocess.run(["iconutil", "-c", "icns", str(iconset),
                    "-o", str(resources / "OpenBurseg.icns")], check=True)
    subprocess.run(["codesign", "--force", "--sign", "-", str(bundle)], check=True)


def windows_tree(output, executable):
    output.mkdir()
    shutil.copy2(executable, output / "openburseg.exe")
    copy_notices(output)


def linux_tree(output, executable):
    binary = output / "bin/openburseg"
    desktop = output / "share/applications/openburseg.desktop"
    icon = output / "share/icons/hicolor/64x64/apps/openburseg.png"
    for destination in (binary, desktop, icon):
        destination.parent.mkdir(parents=True, exist_ok=True)
    shutil.copy2(executable, binary)
    shutil.copyfile(BRANDING / desktop.name, desktop)
    shutil.copyfile(ICON, icon)
    copy_notices(output / "share/doc/openburseg")


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--target", help="optional desktop Rust target triple")
    parser.add_argument("--output", type=Path, help="new path for the app bundle or distribution")
    args = parser.parse_args()
    try:
        platform = desktop_platform(args.target)
        if platform == "macos" and sys.platform != "darwin":
            raise ValueError("macOS packaging requires macOS iconutil and codesign")
        output = args.output or ROOT / "target" / "desktop" / OUTPUT_NAMES[platform]
        output = output.absolute()
        if output.exists() or output.is_symlink():
            raise ValueError(f"Output already exists: {output}")
        executable = build_executable(args.target)
        package = {"macos": macos_bundle, "windows": windows_tree, "linux": linux_tree}[platform]
        output.parent.mkdir(parents=True, exist_ok=True)
        with TemporaryDirectory(prefix=".desktop-build-", dir=output.parent) as staging:
            bundle = Path(staging) / OUTPUT_NAMES[platform]
            package(bundle, executable)
            if output.exists() or output.is_symlink():
                raise ValueError(f"Output already exists: {output}")
            bundle.rename(output)
    except (OSError, ValueError, KeyError, subprocess.CalledProcessError) as error:
        parser.error(str(error))
    print(f"Packaged OpenBurseg in {output}")


if __name__ == "__main__":
    main()
