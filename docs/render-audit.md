# Rendering audit

Use the browser prerequisites in the README. Run from the repository root.
The example requires both test support and Macroquad. It generates its own
mission from the same authored fixture family as the scheduler replay.
The channel test uses only coordinates, XOR and an opaque alpha channel.
Neither path reads game files or writes images.

```sh
cargo test --locked --features graphical,test-support --example render_audit
cargo run --locked --release --features graphical,test-support --example render_audit
cargo build --locked --release --features graphical,test-support --example render_audit --target wasm32-unknown-unknown
python3 -B tools/build_web.py --output target/audit-loader
node tools/render_audit.cjs target/audit-loader/mq_js_bundle.js
```

Reuse the matching loader on subsequent runs. The launcher intercepts all
requests, serves only the example and loader, and records no trace or screenshot.
A completion message is required. Chromium can use SwiftShader, so record
the browser and graphics backend separately from physical GPU results.

## Baseline protocol

Compare the unscaled 320 × 224 RGBA8 target in memory after normalizing GL
row order. The first failure identifies observation and location. Exercise
120 observations including scroll, a production panel at 35, pause and
in-memory save restoration at 65, and campaign reload at 81. Repaint after
both screen replacements and check reuse on every idle redraw. This stage
checks the software adapter and actual GPU transfer. Independent native
composition requires a separate comparison against the same reference.

Release timing excludes all readbacks. After one warm-up run, measure three
120-refresh runs with one idle refresh and a two-observation catch-up each
ten refreshes. Report milliseconds, nearest-rank frame percentiles, effective
refresh rate, application draws and actual texture updates. Preparation
includes the scheduler. Submission ends after flushing the draw. Cold time
starts inside the graphics context. The software path allocates one RGBA
raster per update and keeps one texture, with no additional render target
during measurement. Driver allocation overhead and GPU timings are unknown.
Use identical display settings, hardware, and build flags for comparisons.

## Native Classic

The example also draws terrain, ordered sprites and palette resolve directly
to three targets. It checks 70 terrain colors and masks, then 120 complete
battlefield pictures, including repeated presentations with unchanged
upload counters. A separate overlap test puts a low sprite in front of a
high one behind high terrain. Only the hole in the front sprite should show
the rear sprite. The timed native runs reuse warmed atlas pages. Quad counts
are application submissions, before framework batching.

For a local desktop comparison, run the following only with a complete
user-provided pack in the ignored assets directory. It reads through the
normal pack loader and compares in memory. Do not record or capture the
window. Keep only the count and the first failing observation and coordinate.

```sh
target/cargo/release/examples/render_audit --local-pack
```

All interactive builds start in Macroquad Classic by default. The device path retains the outgoing
tile and sprite list across fades. The audit compares screen publications
for the field, production, settings, house choice, logo, title, tutorial,
briefing, statistics, banners and finale. It steps both fade directions
on the field, production, settings and logo. Readback is test-only.

## Extended coverage

For Extended on desktop or WASM, set `OPENBURSEG_VIEW=extended` at build time
in either profile. Wheel zoom changes coverage around the displayed center.
The logical camera, including its 11 by 8 script checks, stays unchanged.
An arrival outside that logical viewport may be visible in the extra area
when shroud permits. Resize immediately reprojects the retained observation.
Newly exposed areas can remain black until the next publication.

## Display controls

During a mission, open pause options and choose **Graphics** above
Exit Game using the usual cursor or pointer. Use Up and Down to focus a row, Left and Right to adjust
it, Enter to select, and Escape to return. Changes last for the session.
View switches between Classic and Extended. Both use Macroquad.
World zoom and HUD size are independent in Extended.
Radar clicks move the logical camera, and visible status pieces consume hits
before the world. Reset restores Classic with the original fit.

## Output sampling

Pixel alignment snaps Classic scale in drawable pixels and permits fractional
downscaling on smaller windows. Sampling selects nearest (default) or linear on
the final color image. Effects operate once before fit on Classic including HUD,
or before the separate HUD pass in Extended. No optional CPU library is used.

The optional pass uses clamped source neighbors, opaque 8-bit RGB and a single
distinct output. Scale2x and Scale3x select neighbors by exact color equality.
Sharpen uses five times the center minus its four axial neighbors, saturated
to byte range. Smooth averages the same neighbors with center weight four,
rounding half up. Scanlines darken odd source rows to three quarters. CRT
then attenuates two channels by three quarters on each column, cycling the
bright channel from red at the left edge. Each attenuation rounds down.
These discrete kernels use no external tables. The audit requires zero error
against synthetic byte results, including repeated colors and edges.
Extents above 4096 per side or failed shaders bypass the effect and restore
nearest sampling. Select Off to avoid the additional target.

## Qualification run

The tested revision is identified by Git trees `src` at `fafd599c1bbd`
and `examples` at `d411dec0d3c1` (compare with `git rev-parse HEAD:src HEAD:examples`).
The build uses locked release dependencies with graphical and test-support
features. The desktop target is aarch64-apple-darwin. The browser target
is wasm32-unknown-unknown on Chromium 160.0.8195.19, headless ANGLE Vulkan
SwiftShader, texture limit 8192. The desktop GPU model was not queried.
Both runs request vsync, use 960 × 672 windows and disable optional effects.
The cold fixture and reference setup took 1.088 ms on desktop and 3.000 ms in
the browser. These numbers exclude context creation and shader warm-up.

Each target passed 124 software transfer checks, 70 terrain color and 70
priority checks, 120 native Classic frames, 120 unchanged repeats and 85
screen observations. Screen observations also tested recovery by software
from the retained lists. The separate local desktop pass matched 120 Classic
frames and 85 screen observations. No game image is included in the report.

The table shows the median of three warmed runs for each metric over 120
refreshes. Times are milliseconds. Prep includes the scheduler. Allocation
counts include the framework and successful Rust heap allocation and resize
requests, excluding GPU driver allocations. Extended uses a 480 × 336 world
view at 2× with an independently drawn HUD. Quad counts exclude the final
Extended HUD. The two Classic rows per platform are directly comparable.

| Target | Path | Hz | Prep | Submit | p50 | p95 | p99 | Quads | Allocations |
| --- | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| Desktop | Software | 60.02 | 1.433 | 0.457 | 16.675 | 18.106 | 18.660 | 120 | 54814 |
| Desktop | Native | 59.97 | 0.232 | 1.655 | 16.687 | 18.225 | 18.574 | 43178 | 55215 |
| Desktop | Extended | 59.99 | 0.261 | 1.928 | 16.678 | 18.383 | 18.609 | 91696 | 55534 |
| Chromium | Software | 60.00 | 0.558 | 0.050 | 17.000 | 18.000 | 19.000 | 120 | 54814 |
| Chromium | Native | 59.17 | 0.125 | 0.125 | 17.000 | 19.000 | 25.000 | 43178 | 55215 |
| Chromium | Extended | 59.52 | 0.192 | 0.167 | 17.000 | 20.000 | 20.000 | 91696 | 55534 |

Software uploaded 108 frames (30,965,760 bytes) in each run. Both native
paths reported zero warmed atlas writes and no frame uploads. The measured
source texture or three live RGBA8 targets occupy 286,720, 860,160 and
7,741,440 bytes respectively. Those totals exclude the window, audit-only
objects, palette rows and indexed atlases. Each atlas is capped at eight
512 × 512 RGBA8 pages. World targets and their optional effect must fit
128 MiB together with a maximum side of 4096. Fixed screens can retain a
separate set of three 320 × 224 surfaces and one optional output.

### Default decision

Macroquad Classic is the requested default on both targets. Combining backdrop writes with the
first covered tile and reusing unchanged terrain reduced native Classic
submissions from 128,646 to 43,178 quads. Desktop submission still costs
more than the reference. Vsync hides differences and one browser Classic
run reached 29 ms p99. No GPU timestamps or physical browser GPU measurements
are available. Extended remains opt-in. Set `OPENBURSEG_RENDERER=software`
at build time for the explicit reference and `OPENBURSEG_RENDERER=macroquad`
for a native cold start. The pause menu adjusts coverage and output
settings only. Software is reserved for diagnostic builds, tests and recovery.
When the native backend is unavailable, Graphics keeps alignment, sampling
and reset available and discards focus on unavailable controls.

The diagnostic driver injects one-shot shader, allocation and context
failures at device boundaries and checks invalid extents. It rebuilds device
resources from pinned input without a new simulation step. A reported
device failure in play selects software and clears the active effect.
Actual driver loss that also destroys Macroquad's window context and
unreported driver exhaustion are outside this injection test. Physical
controller input and a full visual traversal of every campaign branch on
both devices remain unverified. These are promotion limits.
