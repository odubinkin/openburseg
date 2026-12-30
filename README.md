# OpenBurseg

OpenBurseg is an independent, unofficial engine compatible with the European
Sega Mega Drive release of **Dune II: The Battle for Arrakis**. You supply
the game data locally. The project has no affiliation with or endorsement
from the game's developers, publishers or other rights holders.

## Download and play

[Download OpenBurseg from GitHub Releases](https://github.com/odubinkin/openburseg/releases/latest).
Under **Assets**, choose the archive for your operating system and processor.
Choose **amd64** for Intel or AMD PCs and Intel Macs, or **arm64** for
Apple silicon and ARM64 PCs. You only need the archive and your own ROM.

The builds are unsigned. Only allow an app you trust from the project release
page. If your system reports malware or your administrator blocks the app,
stop and leave the security settings in place.

### Windows

1. Download the `windows` ZIP. Right-click it and select **Extract All**.
2. Open `OpenBurseg-windows` and run `openburseg.exe`. Keep
   `openburseg-extractor.exe` in the same folder.
3. If [Microsoft Defender SmartScreen](https://learn.microsoft.com/en-us/windows/apps/package-and-deploy/publish-first-app)
   shows **Windows protected your PC**, choose **More info** and then
   **Run anyway** if available.

### macOS

1. Open the `macos` ZIP. Move `OpenBurseg.app` to **Applications** and open it.
2. If macOS cannot verify the developer, dismiss the alert. Open **System
   Settings → Privacy & Security**, scroll to **Security**, and click
   **Open Anyway** next to OpenBurseg. Authenticate and confirm **Open**.
   [Apple explains how this exception works](https://support.apple.com/en-us/102445).

### Linux

1. Extract the `linux` tar.gz archive. Open a terminal in the extracted
   `OpenBurseg-linux` folder.
2. Run `./bin/openburseg`. If you see **Permission denied**, grant both
   programs permission to run and start the game again.

   ```sh
   chmod u+x bin/openburseg bin/openburseg-extractor
   ./bin/openburseg
   ```

If **Choose ROM** does not open a dialog, drag the ROM into the game
window or install the desktop portal for your Linux environment.

### First launch on any desktop

1. Prepare your own unmodified European Mega Drive ROM of **Dune II: The Battle
   for Arrakis**. Use the raw file (1,048,576 bytes). Unzip it first if needed.
2. Click **Choose ROM** and select the file, or drag it into the game window.
   OpenBurseg extracts the resources locally and starts the game. Next time, just
   open the app.

If the game says **Unsupported ROM**, check the region and file size, then
compare the hashes below. A header, an interleaved dump or a different
revision changes the hash. Try another dump in the same window.

| Check | Expected value |
| --- | --- |
| SHA-256 | `31979d1d9a5d6fe5c9ae95f3cfc1dd6f9f51e9e075268bb8a9f9ca57da847547` |
| MD5 | `a0797d35cfb48d68ebb8b977d057ba3e` |

### Playing in a browser

If the server supplies the game data, the game loads automatically.
Otherwise, click **Choose ROM** or drop the same ROM onto the page.
The browser extracts the resources in memory without uploading your file. You may need to select it
again after a reload. Click to enable sound when prompted.

## Why play OpenBurseg instead of using an emulator?

- **In-game saves.** Save mid-mission from the pause menu and pick up where
  you left off. Campaign victories automatically save the next mission.
- **Widescreen support.** Extended view uses the extra screen space to show
  more of the battlefield.
- **Map zoom.** Zoom out to plan an attack, then zoom in to position your
  units precisely.
- **Adjustable stereo sound.** Choose the Clear, Balanced or Warm sound
  profile to suit your speakers or headphones.
- **Group selection.** Select several units with a mouse or controller and
  give them all an order at once.

## License and game data

The original OpenBurseg engine, extractor, tools and documentation are
available under the [MIT License](LICENSE). Keep the copyright and permission
notice with copies or substantial portions of this software.
For builds, also include the [third-party notices](THIRD_PARTY_NOTICES.md)
and the accompanying [license texts](licenses/).

The license grants no rights to the original game, its code, graphics,
music, scripts, text or trademarks. Use only a cartridge dump you may
lawfully make and process. Keep the ROM, extracted data and bundled web
build local. See [Rights and distribution](LEGAL.md) for source history
and guidance on sharing a source snapshot.

## Controls and settings

Use the arrow keys to scroll, WASD or the mouse to move the cursor, Enter
or left click to confirm, and Backspace or right click to cancel.
With Modern mouse controls, left click selects or gives orders to selected
units. Drag with the left button to select a group. Right click cancels an
action or clears the selection. The left-handed option swaps these buttons.

On a standard gamepad, use the **left stick** or **D-pad** to move the cursor
as with WASD and to navigate menus. **A** (bottom button) confirms or acts
at the cursor. In Modern mode, hold **A** and move the cursor to draw a box,
then release **A** to select the group. **B** cancels or goes back.
Use the **right stick** to scroll the map and **Start** (Options on DualShock 4)
to pause. In Extended view, press **RT / R2** to zoom in or **LT / L2** to zoom
out. Tap for a single step or hold to keep zooming. In a browser, press
a gamepad button while the page is active so the browser can detect it.

Press **H** or gamepad **Y** to pan back to your first surviving construction
yard without changing the selection. Manual scrolling interrupts the move.
Open **Controls** in Settings for the keyboard, mouse and gamepad references.

Press **P** during a mission to open the pause menu. Find the radar toggle under **Graphics**.
Use the pause cursor or mouse to select a row, Left and Right to change it,
and Back or Escape to return. On desktop, menu preferences take effect
immediately and are saved to `settings.ini` alongside `assets/` and `saves/`.
In the browser, menu preferences last for the current session.
Macroquad starts in Extended at the Classic magnification. Use the wheel or
**+** and **−** to zoom out until the playable map spans the longer window
axis and back to the Classic fit. Extended can
show arrivals beyond the logical viewport when shroud allows. UI Scale
adjusts the battlefield HUD from 50% to 150% of the Classic fit in 5-point
steps. Extended **Pixel Filter** applies Scale2x, Scale3x, Sharpen or Smooth to
the battlefield and HUD. **Display Effect** adds Scanlines or CRT at the
drawable pixel grid and can be combined with any pixel filter. **Sampling**
controls nearest or linear interpolation of the resulting colors.
Both Extended effects update the Graphics page as you change them and apply
throughout the game, including menus, production panels, dialogs and cutscenes.
Classic uses the single **Effect** control for the same screens.
Extended remembers its own choices.
Reset Defaults restores Extended when available, sets both scales to 100% and
turns off the effects. See the [rendering audit](docs/render-audit.md).

A campaign victory automatically saves the next mission if one follows.
Continue or Load Game opens that mission at its briefing.

## Build from source

Install Rust and Cargo and put the [supported ROM](#first-launch-on-any-desktop)
in `rom/`. The extractor checks the SHA-256 of the entire file.

To check your dump on macOS, run the following from the checkout. On
Linux, use `sha256sum` in place of `shasum -a 256`. A different filename
is fine. Other revisions and headered or interleaved dumps are unsupported.

```sh
shasum -a 256 "rom/Dune II - The Battle for Arrakis (Europe).md"
```

Extract the resources and start the game using your dump's filename.

```sh
cargo run --locked -p openburseg-extractor -- "rom/Dune II - The Battle for Arrakis (Europe).md"
cargo run --locked -p openburseg --features graphical --bin openburseg
```

The extractor accepts the ROM path as its first positional argument. When
omitted, it looks next to the extractor, then in the working directory, for
a filename containing `dune` and ending in `.md`, `.gen`, `.bin`, `.smd`,
`.rom` or `.mdx`, ignoring case. ROM validation still requires the supported raw
dump. Use `-o DIR` for a new or empty output directory and `-h` for help.
After successful extraction, a Windows console stays open for five seconds
or until you press Enter.

By default, extraction creates `assets/` next to `saves/` under the same
data directory.

| Platform | OpenBurseg data directory |
| --- | --- |
| macOS | `~/Library/Application Support/OpenBurseg` |
| Windows | `%LOCALAPPDATA%\OpenBurseg` |
| Linux | `${XDG_DATA_HOME:-$HOME/.local/share}/OpenBurseg` |

The desktop game looks for an asset pack next to its executable first, then
in the data directory. An explicit asset directory overrides this lookup.
To launch directly into a mission, also pass the house and mission number,
for example `-- assets atreides 1`.

If a required game resource is missing, run `openburseg-extractor` with
your local ROM and a new or empty output directory. For browser play,
build the [local web bundle](#browser-build) and select your ROM.

Git ignores `rom/`, `assets/` and `target/` at the repository root. Put
custom export directories under `target/` too. Other paths can expose
game data to Git, including ROMs with a Markdown-like `.md` extension.

## Desktop packages

Run `python3 tools/build_desktop.py` with Rust and the locked dependencies
available locally. The result goes under `target/desktop/`. Use `--target`
for a configured Rust cross target or `--output` for a new output path.

- macOS produces `OpenBurseg.app` with its Finder and Dock icon. To pass a
  local asset directory, run
  `open target/desktop/OpenBurseg.app --args "$PWD/assets"`.
- Windows produces `openburseg.exe` with its embedded Explorer and window
  icon. Run the build from a Visual Studio Developer Command Prompt for MSVC,
  or with the target MinGW `windres` on PATH. Set `OPENBURSEG_RC` to use a
  different compatible resource compiler.
- Linux produces a tree with `bin/` and `share/` for a desktop installation
  prefix. Its desktop entry uses `openburseg` on PATH and the icon installed
  in the prefix's `share/icons/hicolor/` directory.

Each package includes the extractor. Drop a ROM onto the Windows extractor
to extract it, or onto `openburseg.exe` or the macOS `OpenBurseg.app` to
extract it and launch the game on success. On Linux, run `openburseg path/to/rom.md`
for the same effect. Close the game before dropping a ROM onto its app icon. Use a new or empty
asset directory for each extraction. A populated asset directory is preserved.

## Extractor library

`openburseg-extractor` is also a Rust library. Add it as a dependency and use
the same extraction operation as the CLI:

```rust
let report = openburseg_extractor::extract("rom/your-dump.md", "assets")?;
println!("Extracted {} resources", report.assets);
```

The exporter checks the ROM revision and validates the named resource pack
using the engine's asset loaders. The engine has no dependency on the
extractor.

## Tests and headless tools

Install the LLVM coverage tools for the active Rust toolchain:

```sh
rustup component add llvm-tools-preview
```

Run `cargo test --locked -p openburseg --features graphical` to include both
library and graphical host tests. Cargo enables the 37 library and 62 host
asset tests automatically when it finds `assets/asset-format.txt` or
`assets/asset-manifest.tsv`. With neither marker, those tests are ignored.
A partial installation with a marker is tested so missing data is reported.
The graphical tests use a silent score scheduler driven by simulated time.
Tests of actual output devices and network qualification remain opt-in.

Set `OPENBURSEG_SKIP_ASSET_TESTS=1` to keep the asset tests ignored even
with a local pack. Explicit `--include-ignored` still runs ignored tests.

To measure coverage, run the asset-independent Rust suite or the full suite
with locally extracted assets:

```sh
python3 tools/test_coverage.py public
python3 tools/test_coverage.py full
```

- `public` runs the asset-independent Rust tests. Pass `--browser` to also
  check the data-free web distribution and file picker, as CI does. On macOS
  the suite includes the AudioQueue smoke test, which uses synthetic audio
  and requires an output device.
- `full` runs the covered packages' Rust tests for the current platform,
  including tests marked ignored by Cargo, then runs the browser smoke test.
  It checks the extracted `assets/` directory and selects the local ROM
  through the browser file picker. It also requires an
  available platform audio output, Node.js, Playwright, Chromium, and the
  `wasm32-unknown-unknown` Rust target. On macOS the native entry-point test
  opens the application window briefly in a graphical session.

Both modes cover the game, including the native host, and the source checker.
The native mission replay pins version 1 of the random stream. It expands the
three seed bytes in little-endian order and reads each SplitMix64 word from
its low byte first. Inclusive range selection preserves the original weights
and spends one byte per call.

Run the native reference checks directly with
`cargo test --locked -p openburseg --lib scheduler::replay_tests`.
The recorded workload uses authored fixtures and reports the first changed
tick, phase, and field. The browser checks run through the normal WASM build
and the local ROM picker.

Run the extractor's existing tests separately with
`cargo test --locked -p openburseg-extractor`. Include its ignored tests with
`-- --include-ignored` when the extracted assets and local ROM are available.
Set `OPENBURSEG_TEST_ROM` if the ROM uses a different path from the one in
[Build and play](#build-and-play).

To audit test classifications, run `python3 tools/test_coverage.py full --force`
with the local game data unavailable. Cargo continues through the covered
packages' test targets, so the output shows which ignored tests passed without
game data. Failures still make the command exit nonzero.

Linux graphical builds require pkg-config and the libudev development headers
(`pkg-config` and `libudev-dev` on Debian or Ubuntu).

Tests run on the host platform. CoreAudio runs on macOS, ALSA on Linux, and
WinMM on Windows. A Linux container can run the native tests independently
with the ALSA development package and an available PCM endpoint.

Set up the browser checks for either suite from the checkout:

```sh
rustup target add wasm32-unknown-unknown
cargo fetch --locked
npm install --prefix target/web-smoke --no-audit --no-fund playwright@1.66.0
PLAYWRIGHT_BROWSERS_PATH="$PWD/target/web-smoke/browsers" \
  target/web-smoke/node_modules/.bin/playwright install --only-shell chromium
python3 tools/test_coverage.py public --browser
```

Each mode writes text and JSON summaries plus a per-line `lines.lcov` report
under `target/coverage/<mode>/`. Native coverage counts each executable
Rust source line once across the measured binaries, including mapped test
code. The reports also retain LLVM's original summary, which can count
the same line separately for different generic function instantiations.
Source comments marked `coverage-exclude` document proven unreachable
lines. `summary.json` records each exception, and reporting fails if any
marked line executes. `lines.lcov` retains the unadjusted source line counts.
The browser smoke test checks WebAssembly and JavaScript
separately. CI uploads the public coverage summaries as a build artifact.
Pass `--offline` to use cached Cargo dependencies.

```sh
cargo run --locked -p openburseg --bin openburseg-check -- verify-assets assets
cargo run --locked -p openburseg --bin openburseg-check -- simulate assets a 1 1000
```

On Unix, `python3 tools/cargo_guard.py` can be used in place of `cargo` for
guarded local builds.

## Source layout and checks

- `src/world/` contains mission state, rules, and simulation. The scheduler
  coordinates actor passes, campaign transitions, and suspended modal input.
- `src/presentation/` prepares and renders game state. The graphical entry
  point is `src/bin/play.rs`. Its frame phases live in `src/bin/host/`.
- `extractor/src/` reads a local cartridge image and writes the named asset
  pack. The engine and graphical host consume the pack independently.
- `tools/source-check/` contains the Rust source validator used in CI.
- `tools/provenance.py` checks source files for embedded data and compares
  candidates with separately supplied local inputs during an audit.

Run the same source check locally with:

```sh
cargo run --locked -p openburseg-source-check
python3 -B tools/provenance.py public
```

Explain authored opaque literals with a nearby `provenance:` comment.
The public and full suites run this check without loading game data.

For a local provenance review, compare source literals and explicitly
selected build outputs against your verified inputs:

```sh
rom_path="rom/Dune II - The Battle for Arrakis (Europe).md"
python3 -B tools/provenance.py local --rom "$rom_path" --artifact target/web/openburseg.wasm
OPENBURSEG_AUDIT_ROM="$rom_path" cargo test --locked -p openburseg \
  test_fixtures::provenance::authored_resource_bytes_do_not_match_stock_files -- --include-ignored --nocapture
```

Pass `--artifact` again for each release or test binary being reviewed. The
audit reports locations and lengths. Review format headers, derived geometry
and coincidental byte sequences in their source context, and resolve any
confirmed data fragment before sharing a build.

The check limits tracked and non-ignored project files to 1000 physical lines,
including tests. Production Rust files need a module summary (`//!`) and
Rustdoc for item declarations (`///`). Describe named inputs in a Markdown list
and non-unit outputs in a `Returns` sentence or section. For example, use this format for a coordinate lookup.

```text
/// Locate a visible cell within the battlefield viewport.
///
/// - `column` The zero-based column in the viewport.
/// - `row` The zero-based row in the viewport.
///
/// Returns the world cell if it is inside the active map.
```

Test-only declarations are identified from Rust configuration and standard Cargo
test targets. Platform-specific production code is checked in the same run.

## Private network play

Open **Multiplayer** from the title screen for two or three houses. Desktop
players can host a LAN or relay room. Browser players can join a relay room.
See [player and relay instructions](docs/network.md) and
[qualification results](docs/network-testing.md).

## Browser build

On a Unix host with Python 3, the Rust WebAssembly target, and the locked
Cargo dependencies available locally:

```sh
rustup target add wasm32-unknown-unknown
python3 tools/build_web.py
python3 -m http.server --bind 127.0.0.1 --directory target/web 8000
```

The build requires an empty or new output directory. Use `--output` to choose
a fresh directory for another build. The output contains the application and
its notices. It can be built without a cartridge or extracted assets.

Open <http://127.0.0.1:8000> and select your ROM. Keep it outside the
served directory.

For optional automatic loading on a private server, run
`python3 tools/pack_local.py` on the extracted `assets/` directory.
Keep the resulting `target/local-assets/assets.pack` separate from the
distribution. For custom paths, use `--output` and pass the distribution
path as `--web-root` to the pack command.

### Deploy with Docker Compose

Set `FRONTEND_TRAEFIK_DOMAIN` to the public hostname. The deployment uses the
existing `dokploy-network` network and a Traefik instance configured with the
`websecure` entry point and `letsencrypt` certificate resolver.

Deploy through Dokploy or start Compose directly. Compose creates
`openburseg-web-assets` automatically. Set `OPENBURSEG_WEB_ASSETS_VOLUME`
if you need a different volume name.

```sh
export FRONTEND_TRAEFIK_DOMAIN=game.example.com
docker compose -f docker-compose.web.yml up --build -d
```

The web stack starts with an empty volume. To enable automatic loading, copy
your pack into the volume on the deployment host. Nginx makes this pack
publicly downloadable at `/assets.pack`. The command reads the pack produced by
`tools/pack_local.py` from the current checkout. An existing pack in the volume
must have permissions that let the Nginx worker read it, such as `0644`.

```sh
docker run --rm -i \
  --mount "type=volume,src=${OPENBURSEG_WEB_ASSETS_VOLUME:-openburseg-web-assets},dst=/assets" \
  nginx:alpine sh -ec 'cat > /assets/assets.pack.tmp && test -s /assets/assets.pack.tmp &&
    chmod 644 /assets/assets.pack.tmp && mv /assets/assets.pack.tmp /assets/assets.pack' \
  < target/local-assets/assets.pack
```

The browser loads a valid hosted pack automatically on page load. If the
hosted pack is unavailable or invalid, the page asks for a local ROM.
Nginx picks up newly uploaded packs without a restart. Use
`docker compose -f docker-compose.web.yml down` to stop the deployment while
keeping the pack. Adding `--volumes` deletes the assets volume and its contents.
