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

Select the experimental battlefield with the build-time environment
variable `OPENBURSEG_RENDERER=macroquad` in a debug graphical build.
Software Classic remains the default. The device path retains the outgoing
tile and sprite list across fades. The audit compares screen publications
for the field, production, settings, house choice, logo, title, tutorial,
briefing, statistics, banners and finale. It steps both fade directions
on the field, production, settings and logo. Readback is test-only.

## Extended coverage

For an experimental desktop or WASM build, set both
`OPENBURSEG_RENDERER=macroquad` and `OPENBURSEG_VIEW=extended` at build time
in the debug profile. Wheel zoom changes coverage around the displayed center.
The logical camera, including its 11 by 8 script checks, stays unchanged.
An arrival outside that logical viewport may be visible in the extra area
when shroud permits. Resize immediately reprojects the retained observation.
Newly exposed areas can remain black until the next publication.

## Display controls

During a mission, open pause options and choose **Graphics** above
Exit Game using the usual cursor or pointer. Use Up and Down to focus a row, Left and Right to adjust
it, Enter to select, and Escape to return. Changes last for the session.
Extended selects the native renderer. World zoom and HUD size are independent.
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
