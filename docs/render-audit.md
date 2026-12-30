# Rendering audit

The [incremental scrolling review](specs/performance-scrolling.md) covers the retained terrain path, full redraw comparisons and fallback conditions. Earlier scrolling measurements below predate that change.

Hardware Classic is the pixel reference for gameplay and fixed screens. Extended uses the same device renderer with independent world and HUD projections.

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
in-memory save restoration at 65, and campaign reload at 81. Compare each live Classic output against the fixed-screen tile publication.
After the panel and pause, restore the retained frame and verify that it
matches the Classic readback. Check idle draws for redundant uploads.
Fixed screens compare a forced redraw against the ordinary cache.

Release timing excludes all readbacks. After one warm-up run, measure three
120-refresh runs with one idle refresh and a two-observation catch-up each
ten refreshes. Report milliseconds, nearest-rank frame percentiles, effective
refresh rate, application draws and actual texture updates. Preparation
includes the scheduler. Submission ends after flushing the draw. Cold time
starts inside the graphics context. Driver allocation overhead and GPU timings are unknown.
Use identical display settings, hardware, and build flags for comparisons.

### Battlefield parity

The parity run drives independent Classic and Extended simulation histories
with the same commands for 120 observations. It compares the scheduler
report, pass order, audio commands, logical camera, display tick and serialized
simulation state in memory. Classic renders the pinned publication at 320 × 224.
The fixed-screen Classic renderer also resolves the requested world crop at
one pixel per sample, excluding independently placed HUD pieces. The live
and fixed-screen paths share indexed shaders and tile data.
The audit checks every world pixel, including terrain priority and sprite
occupancy, then independently samples the HUD and pointer over the world.
It counts occurrences of scrolling, the production screen, pause and restore,
and a campaign reload. A missing role, delayed display tick, incorrect
priority, displaced camera and stale outer tile each exercise the first
mismatch reporting. The optional local-pack run uses the same comparisons
without injected faults.

The two Classic reference changes in Refactoring 04 have separate causes.
The baseline radar draws a pointer-linked sprite in Classic and a viewport
outline in Extended. The common outline now uses the published view in both
modes. The authored replay updates the published pieces and pixels for this
change. Its camera, palette, scheduler, audio and simulation fields still
match the original expectations.

Terrain now uses the current cell across the full capture. A bloom restoration
publishes its restored ground immediately. Its burst and subsequent spice
changes continue on their own clocks. Exterior impact probes still update
their simulation fields and emit effects. Their former display-only writes
to wrapped cells no longer persist until a scroll. Ownership markers use the
active building's owner and the accepted image banks. The authored replay
matches its existing expectations. Separate boundary fixtures exercise the
terrain changes.

### State and animation matrix

The paired histories each cover 120 observations. Together they reload
from full to centered and from centered to full. Both capture the panel,
save and pause boundaries while the displayed camera and replay stay aligned.
Each region runs a separate 96-observation terrain and radar workload and
a 64-observation actor and HUD workload. Their counters require visible
events and accepted images before the audit credits a case.

| Family | Observed evidence on each map |
| --- | --- |
| Moving units | Two tank facings, fourteen aircraft positions, five rough-motion offsets, all three harvester secondary frames and their first wrap, four frigate images, a lethal hit and release. |
| Combat and terrain | A projectile, six two-frame effect lifetimes, simultaneous effects, all four extra margins, a missing tile followed by a drawable replacement, and a periodic dust cycle from absent through wrap. The live presentation tests check restored ground and the shroud and ownership boundaries. |
| Buildings | Construction preview and confirmed placement, a production order, repair marker blink, a damaging hit and demolition. Terrain tests also change and restore owner markers. |
| Selection and placement | Friendly and hostile selection and clearing. Each map has sixteen device comparisons of valid and invalid previews at two pointer positions. The placement tests also confirm and leave relative navigation. |
| HUD | Credit glyph revisions, warning visibility and expiry, portraits, bar and production roles. Separate HUD sampling covers the 50% and 150% endpoints and intermediate fractional scales. |
| Radar | Disabled, animated activation and power loss, reactivation, four quadrant reflections, row updates and sixty-four image revisions. There are separate checks for map fit, panning, hovering and recovery. |
| Scene changes | Both outcomes hold the same world extent during 204 battlefield observations, including all fade steps. The audited transition then enters the authored banner. |

The fractional HUD comparison detects source texel ties at 150%.
The HUD shader selects the next texel in drawable order at an exact
boundary, including reflected glyphs. The world shader and final sampling
settings keep their own sampling rules. Two idle draws compare the
complete published composition during the changing sequences.

## Native Classic

The example also draws terrain, ordered sprites and palette resolve directly
to three targets. It checks 70 terrain colors and masks, then 120 complete
battlefield pictures, including repeated presentations with unchanged
upload counters. A separate overlap test puts a low sprite in front of a
high one behind high terrain. Only the hole in the front sprite should show
the rear sprite. The timed native runs reuse warmed atlas pages. Quad counts
are application submissions, before framework batching.

The desktop local run checks 120 camera and palette observations for each of
the 27 missions, their initial production choices, the full tutorial, and
briefings through deployment. The desktop fixture run includes placement,
group counts, filtered seat views, and forward and backward replay seeks.

For a local desktop comparison, run the following only with a complete
user-provided pack in the ignored assets directory. It reads through the
normal pack loader and compares in memory. Do not record or capture the
window. Keep only the count and the first failing observation and coordinate.

```sh
target/cargo/release/examples/render_audit --local-pack
```

Interactive builds default to Macroquad Extended. The device path retains the outgoing
tile and sprite list across fades. The audit compares screen publications
for the field, production, settings, house choice, logo, title, tutorial,
briefing, statistics, banners and finale. It steps both fade directions
for every sampled picture, including each Graphics option. Readback is test-only.

The campaign workload drives victory and defeat through the result callback.
It checks flag motion, the Classic reference, the Extended world and HUD at
480 × 352, and the palette holds until the authored banner. A simulated
context failure mid-fade checks that the same pinned observation can be
rendered again in Classic. Indexed layers, procedural radar ink and the separate Extended HUD
all consume the published blackening step.

## Extended coverage

To start in Classic on desktop or WASM, set `OPENBURSEG_VIEW=classic` at
build time. Extended starts at the same scale as a fitted 320 × 224 picture.
The limiting window axis determines the maximum. At minimum zoom, the playable map spans the longer window axis. The wheel and **+** and **−** keys change coverage around the displayed center. Both endpoints follow the current window.
The logical camera, including its 11 by 8 script checks, stays unchanged.
An arrival outside that logical viewport may be visible in the extra area
when shroud permits. A resize or zoom reprojects the retained observation
when its captured terrain and sprites cover the new view. A larger request
holds the last complete picture until a publication covers it. Pointer hits
use the view that was displayed.

## Display controls

During a mission, open pause options and choose **Graphics** using the cursor
or pointer. Use Up and Down to focus a row, Left and Right to adjust it,
Enter to select, and Escape to return. Desktop preferences persist in
`settings.ini`. Browser preferences last for the current session.
View switches between Classic and Extended. Both use Macroquad.
World zoom and HUD size are independent in Extended. The HUD ranges from
50% to 150% of Classic in five percentage point steps. The radar moves to
the lower left if the status stack needs the space. Both building and
pause transitions keep the battlefield projection until the panel appears.
The white radar outline tracks the clipped world view. Radar clicks center
the logical camera on the chosen dot within the existing pan limits. Visible
status pieces consume hits before the world. Reset restores Extended with both scales at 100%.

## Output sampling

Fit scales the Classic picture to the limiting window axis, including
fractional scaling. Sampling selects nearest (default) or linear. Classic
uses its single Effect before fit throughout the game. Extended applies
Pixel Filter before fit on all authored screens and Display Effect on the
drawable grid. Gameplay and fixed-aspect screens share the drawable mask.
Desktop settings
seed both layouts from a legacy `graphics_effect` name. Valid explicit
`graphics_pixel_filter` and `graphics_display_effect` names take precedence
for Extended. The browser keeps these preferences in memory.

Extended uses the visible world's pixel grid for Linear and pixel filtering.
For Nearest with the pixel filter off, it renders the world at drawable
size. The HUD resolves into compact transparent groups at the authored
UI resolution and composites independently of world zoom. Credits, notices
and radar have independent placement and storage. The procedural radar
outline and cursor keep their geometric size and existing picking rules.

Scale2x and Scale3x compare whole samples and copy the selected coverage.
Smooth and Sharpen keep the center coverage and use the center where a
neighbor is transparent. Transparent color starts at zero, and Linear
interpolates premultiplied colors before source-over blending. The aligned
audit compares exact bytes. An exact 2x texel boundary may select either
adjacent sample on each axis, independently for world and HUD. The Linear
comparison allows one byte for fixed-point interpolation and blending.

Scanlines darken odd drawable rows to three quarters in Extended. CRT then
attenuates two channels by three quarters per column, cycling the bright
channel from red at the left edge. Each attenuation rounds down. The
portable pass uses one bounded composite target for the world, HUD and
radar outline. The cursor draws afterward. The audit compares this
whole-picture mask across pan, zoom, UI scale changes and drawable DPI.
The Apple M1 multiplicative blend trial differed in 204 of 512 pixels,
including samples over a translucent edge. The composite shader matched the
integer attenuation rule in all 18 drawable mask checks. The final-picture
audit covered 280 combinations of region, sampling, filtering, masking and
fade, including the unattenuated cursor.

## Refactoring 03 review

| Blocks | Review and regression evidence |
| --- | --- |
| 01–02 | The replay checks semantic state and audio. The device comparison pins one publication, checks its camera pair and tests idle reuse. |
| 03–05 | Atlas uploads now extend edge texels through the existing gutter. Seven fractional scales cover flipped opaque tiles over contrasting ground on a 97 × 81 target. Independent comparisons cover terrain color, priority, sprite occlusion and complete Classic output. |
| 06–07 | Both map sizes use the same projection for world clicks and construction scores. The publication retains the cell with its geometry. Four synthetic building types cover legal and illegal sites outside Classic at two pointer positions each. |
| 08 | The HUD uses the displayed extent for the radar rectangle and the row generator's map origin for clicks. Tests cover fractional DPI, clipped maps, hidden radar, independent UI size and device outlines at two zooms. Changing only UI size retains world targets. |
| 09 | The previous harness applied fades to four screen families. All sampled screens now compare every fade step in both directions, including recovery from retained data. These samples do not traverse every gameplay branch. |
| 10–11 | Synthetic kernels, unsupported effects, device fault injection, Classic reference comparisons, native default and the two release targets are covered below. Physical device limitations remain. |

## Refactoring 04 performance

```sh
cargo run --locked --release --features graphical,test-support --example render_audit -- --profile-workloads
```

The profile measures 36 refreshes per run, once to warm the renderer and
three times to report metrics. Each run uses the same authored mission,
camera, input, projection sizes and requested vsync. World submissions,
HUD and pointer quads are recorded separately. The measured loop performs
no readback. The mixed 120-refresh run still measures all three paths.

The corrected comparison starts at `9f5d80442466` with the same counters
and release flags. The following desktop medians are milliseconds over
three runs. Prep includes the authored actor and publication work. Submit
includes target configuration, device passes and the final composition.

| Workload | Prep before → after | Submit before → after | p50 after | p95 after | p99 after |
| --- | ---: | ---: | ---: | ---: | ---: |
| Idle | 0.002 → 0.001 | 0.428 → 0.275 | 16.657 | 21.522 | 25.224 |
| Scroll | 0.087 → 0.067 | 2.731 → 3.024 | 16.670 | 17.703 | 19.164 |
| Dense combat | 0.367 → 0.319 | 2.107 → 1.677 | 16.667 | 17.675 | 19.113 |
| Credits only | 0.151 → 0.092 | 1.743 → 0.470 | 16.630 | 20.327 | 21.596 |
| Radar | 0.137 → 0.102 | 1.958 → 0.508 | 16.664 | 17.641 | 18.329 |
| Fade | 0.003 → 0.003 | 1.174 → 1.305 | 16.654 | 17.565 | 17.707 |
| Map fit | 0.003 → 0.004 | 0.546 → 0.649 | 16.670 | 17.617 | 17.697 |
| Resize with Sharpen | 0.001 → 0.002 | 22.055 → 3.555 | 16.664 | 17.700 | 18.319 |

- Reprojecting covered terrain retains its world batch and clips submissions
  to the smaller displayed rectangle. The resize workload drops from
  2,214,144 terrain tile visits and 4,430,808 atlas lookups to zero terrain
  tile visits and 2,520 lookups. Terrain submissions drop from 4,428,288
  to 126,864. Scrolling requests a new capture and keeps the full terrain
  preparation path. Its submit variation across runs is visible at the
  application boundary while the interval remains near the vsync limit.
- Accepted world tiles are compared in draw order. Credits and radar leave
  both indexed targets and their color resolve untouched. Combat sprite
  submissions fall from 1,188 to 834. Fades retain the index layers and
  still resolve the changed palette. The 36 palette updates transfer
  9,360 bytes. Each workload submits 2,484 HUD quads and 36 pointer quads.
- The accepted radar image is shared with prepared geometry. Measured
  complete radar renders on the changing workloads drop from 2,368 rows
  to 128, the rows used to seed the image. The radar callback still emits
  100 rows, including animated quadrants. Credits-only preparation copies
  29,696 bytes of retained list and private image data, down from 101,376.
  Allocation requests fall from 1,922 to 1,673. Additional list storage
  reuse would change how old publications are pinned and was left out.
- The resize run reallocates 144 surfaces with either build. Reusing the
  effect program with a source-size uniform eliminates 36 repeated shader
  compilations. The peak tracked storage, including the resize overlap, is
  4,042,244 bytes. The other workloads peak at 8,790,276 bytes. Surface,
  atlas-page and palette backing share a budget checked before allocation.
  The profile counts renderer-owned RGBA8 backing, with driver overhead,
  framebuffer storage and GPU timestamps unavailable.
- The audit compares both index layers and resolved color against 126 full
  rebuilds with terrain culling disabled. Seven pinned scenes are drawn
  again after later writes. The native measured loops report zero complete
  CPU frame uploads. Atlas uploads for new images and palette changes
  remain independent of full-frame presentation.

## Refactoring 04 qualification

The release example exercises seven window layouts on both playable map
sizes. The matrix uses 240 × 168, 320 × 224, 960 × 672, 1920 × 1080,
480 × 840 portrait and 1792 × 448 ultrawide, plus 960 × 672 at a density
of two. These cases use the requested drawable sizes on actual offscreen
targets. Each tries minimum, intermediate and maximum world zoom, and HUD
scales of 50%, 115% and 150%. It checks the world pixel grid for the linear
sampling path and keeps the same publication across all view changes.

The fractional world probes project drawable pixel centers into the
Classic world crop. A source boundary within half of the device's
reported drawable subpixel, plus the 32-bit transform allowance, permits
the adjacent source samples only. Chromium reports four subpixel bits.
At 320 × 224 map fit that precision accounts for a nearest-sample boundary
at drawable coordinate (104, 5). The aligned pixel and HUD comparisons
still require their exact expected bytes.

The final audit explicitly releases its native world targets and checks
Classic reconstruction at the same palette step. It also exhausts and
reuses eight atlas pages while a previously drawn tile stays referenced.
One-shot failures still cover unsupported target dimensions, allocation,
shader compilation and context loss. The regression suite covers overlapping
target reservations without making oversized device allocations.

The local pack check uses the ordinary loader and an in-memory save round
trip. The audit retains each scenario's mission conditions so the save
decoder can match the original definition. The optional local qualification
compared 120 observations, 8,601,600 aligned samples and 11,673,600 extra
world samples. It stored no local-pack images or replay data.

The review reproduced a missing terrain-marker source when the lower-right
quadrant used the radar bank. The capture checks all four marker tiles and
the synthetic test covers both clipping and save restoration.

The qualified source trees are `src` at `0ff6ed57739e` and `examples` at
`412f01fb4a29`. The launcher tree is `tools` at `3c558db4a974`.
Both builds use locked release dependencies with `graphical,test-support`.
The desktop target is `aarch64-apple-darwin`, Apple M1 on Apple's OpenGL
4.1 Metal-backed driver. WASM uses `wasm32-unknown-unknown`, Chromium
160.0.8195.19 and headless ANGLE Vulkan SwiftShader. The browser reports
an 8,192-pixel texture limit. The renderer caps requests at 4,096 or the
device limit, whichever is lower. Both environments use a 960 × 672
drawable for the mixed timing runs. The window matrix uses the separate
offscreen sizes above.

| Compared on each platform | Total |
| --- | ---: |
| Paired scheduler and display observations | 240 |
| Exact aligned world samples | 17,203,200 |
| Exact extra Extended world samples | 23,347,200 |
| Targeted terrain, radar, actor and HUD observations | 320 |
| Campaign battlefield observations | 816 |
| Authored screen observations | 492 |
| Full index and color rebuild comparisons | 126 |
| Window projections and drawable reference probes | 42 and 23,142 |

The compared histories had zero unexplained pixel, state or clock
mismatches. The procedural outline ran without either retired resource.
Replay expectations only change for the documented display observations.
Physical browser GPUs, other browser engines, OS-driven resize and DPI
events outside the audited drawable configurations, and unrecoverable
driver loss remain untested. Recovery checks cover supported device errors
and explicit release of the render targets. GPU timestamps are unavailable.

The browser profile below uses the same 36-refresh workloads as the
desktop profile, with headless SwiftShader. Times are milliseconds and
each row is the median of three warmed runs. The browser timer has
millisecond resolution. Zero measured prep means the average fell below
that resolution. The observed frame intervals exceeded the requested
vsync interval on several workloads.

| Workload | Hz | Prep | Submit | p50 | p95 | p99 | Terrain / sprites / resolve | Allocations | Upload bytes |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | --- | ---: | ---: |
| Idle | 21.00 | 0.000 | 0.167 | 45 | 64 | 66 | 0 / 0 / 0 | 218 | 0 |
| Scroll | 12.20 | 0.111 | 2.306 | 80 | 96 | 104 | 187,338 / 108 / 36 | 2,069 | 0 |
| Dense combat | 17.92 | 0.250 | 0.528 | 55 | 77 | 85 | 10,080 / 834 / 26 | 11,340 | 0 |
| Credits only | 21.60 | 0.083 | 0.278 | 45 | 54 | 63 | 0 / 0 / 0 | 1,673 | 0 |
| Radar | 19.39 | 0.083 | 0.222 | 48 | 63 | 83 | 0 / 0 / 0 | 1,666 | 0 |
| Fade | 15.53 | 0.000 | 0.306 | 61 | 100 | 105 | 0 / 0 / 36 | 325 | 9,360 |
| Map fit | 21.03 | 0.000 | 0.111 | 43 | 70 | 81 | 0 / 0 / 0 | 218 | 0 |
| Resize with Sharpen | 36.22 | 0.000 | 1.139 | 27 | 35 | 35 | 126,864 / 144 / 36 | 1,144 | 0 |

Each browser workload adds 2,484 HUD quads and 36 pointer quads. Peak
tracked memory is 4,042,244 bytes for repeated resize and 8,790,276 bytes
for the other workloads. Resize uses 144 target allocations and no shader
compilations on warmed runs. These figures describe the emulated browser
configuration.

The mixed run uses nearest sampling and effects off. Extended covers a
480 × 336 world rectangle at 2×. The shader sees the full 960 × 672 target
before placing the HUD. The table reports medians of three warmed runs.
Times are milliseconds. Quads here exclude the separate Extended HUD
and pointer, which the workload table counts independently.

| Platform | Path | Hz | Prep | Submit | p50 | p95 | p99 | Quads | Allocations |
| --- | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| Desktop | Software Classic | 60.02 | 1.322 | 0.413 | 16.667 | 17.545 | 18.769 | 120 | 54,214 |
| Desktop | Macroquad Classic | 60.02 | 0.247 | 1.678 | 16.662 | 17.632 | 17.754 | 42,540 | 54,753 |
| Desktop | Macroquad Extended | 60.01 | 0.254 | 0.916 | 16.665 | 17.624 | 17.744 | 78,445 | 54,540 |
| Chromium | Software Classic | 17.99 | 2.092 | 0.117 | 52 | 76 | 107 | 120 | 54,214 |
| Chromium | Macroquad Classic | 20.53 | 0.175 | 0.433 | 48 | 61 | 71 | 42,540 | 54,753 |
| Chromium | Macroquad Extended | 18.31 | 0.258 | 0.608 | 48 | 89 | 122 | 78,445 | 54,540 |

The Software Classic loop uploads 30,965,760 bytes in 108 updates. Both
Macroquad loops record zero uploads after warming. The mixed runs use
286,720, 860,160 and 7,741,440 bytes for the source texture or render
targets respectively. The desktop frame interval stays near 60 Hz vsync.
Headless browser intervals measure SwiftShader and its frame scheduling.

## Historical qualification run

The tested revision is identified by Git trees `src` at `d756465e8d3a`
and `examples` at `532232e82b4c` (compare with `git rev-parse 10fc478:src 10fc478:examples`).
Only host formatting and fixture documentation changed after timing.
The build uses locked release dependencies with graphical and test-support
features. The desktop target is aarch64-apple-darwin. The browser target
is wasm32-unknown-unknown on Chromium 160.0.8195.19, headless ANGLE Vulkan
SwiftShader, texture limit 8192. The desktop GPU model was not queried.
Both runs request vsync, use 960 × 672 windows and disable optional effects.
The cold fixture and reference setup took 0.531 ms on desktop and 1.000 ms in
the browser. These numbers exclude context creation and shader warm-up.

Each target passed 124 software transfer checks, 70 terrain color and 70
priority checks, 120 native Classic frames, 120 unchanged repeats and 492
screen observations. Screen observations also tested recovery by software
from the retained lists. The separate local desktop pass matched 120 Classic
frames and 492 screen observations. No game image is included in the report.

The table shows the median of three warmed runs for each metric over 120
refreshes. Times are milliseconds. Prep includes the scheduler. Allocation
counts include the framework and successful Rust heap allocation and resize
requests, excluding GPU driver allocations. Extended uses a 480 × 336 world
view at 2× with an independently drawn HUD. Quad counts exclude the final
Extended HUD. The two Classic rows per platform are directly comparable.

| Target | Path | Hz | Prep | Submit | p50 | p95 | p99 | Quads | Allocations |
| --- | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| Desktop | Software | 60.02 | 1.429 | 0.453 | 16.665 | 18.553 | 18.790 | 120 | 54814 |
| Desktop | Native | 60.02 | 0.258 | 1.697 | 16.668 | 18.229 | 18.430 | 43178 | 55215 |
| Desktop | Extended | 60.02 | 0.258 | 1.940 | 16.666 | 18.128 | 18.636 | 91696 | 55534 |
| Chromium | Software | 60.00 | 0.600 | 0.050 | 17.000 | 18.000 | 19.000 | 120 | 54814 |
| Chromium | Native | 59.97 | 0.142 | 0.125 | 17.000 | 18.000 | 20.000 | 43178 | 55215 |
| Chromium | Extended | 60.00 | 0.150 | 0.225 | 17.000 | 19.000 | 19.000 | 91696 | 55534 |

Software uploaded 108 frames (30,965,760 bytes) in each run. Both native
paths reported zero warmed atlas writes and no frame uploads. The measured
source texture or three live RGBA8 targets occupy 286,720, 860,160 and
7,741,440 bytes respectively. Those totals exclude the window, audit-only
objects, palette rows and indexed atlases. Each atlas is capped at eight
512 × 512 RGBA8 pages. World targets and their optional effect must fit
128 MiB together with a maximum side of 4096. Fixed screens can retain a
separate set of three 320 × 224 surfaces and one optional output.

### Default decision

The original qualification used Macroquad Classic on both targets. Combining backdrop writes with the
first covered tile and reusing unchanged terrain reduced native Classic
submissions from 128,646 to 43,178 quads. Desktop submission still costs
more than the reference. Vsync hides differences and one browser Classic
run reached 21 ms p99. No GPU timestamps or physical browser GPU measurements
are available. Extended is the default. Use `OPENBURSEG_VIEW=classic` at
build time for Classic. The Graphics menu selects the view and effects.
The earlier timing tables include the retired CPU renderer for historical
comparison. The current audit measures Classic and Extended only.

The diagnostic driver injects one-shot shader, allocation and context
failures at device boundaries and checks invalid extents. It rebuilds device
resources from pinned input without a new simulation step. A reported
battlefield device failure propagates to the host. A fixed-screen failure
discards its device cache so the next publication can recreate it.
Actual driver loss that also destroys Macroquad's window context and
unreported driver exhaustion are outside this injection test. Physical
controller input and a full visual traversal of every campaign branch on
both devices remain unverified. These are promotion limits.

## Refactoring 05 wheel baseline

The shared host decision reproduced the outward hold on the 269c3dd render
path. The stationary full-map fixture uses the production accumulator and
publishes the earlier preparation before preparing the current request.
There is no lookahead. The exact 50 Hz fixture skipped two usable
publications and first moved after three refreshes (60 ms), in a 12-point
jump. It settled one refresh after the final outward event. The mirrored
inward fixture moved on the input refresh with four-point steps. With no
tick the outward fixture had no new coverage. Three ticks per refresh
covered each request immediately.

| Refresh schedule | First outward motion | Last outward request to settle | Longest stationary interval during outward input | Largest outward step | Distinct usable publications skipped |
| --- | ---: | ---: | ---: | ---: | ---: |
| One tick per refresh | 3 refreshes / 60 ms | 1 / 20 ms | 60 ms | 12 points | 2 |
| 60 Hz with 50 Hz observations | 13 / 217 ms | 2 / 33 ms | 200 ms | 48 points | 9 |
| 120 Hz with 50 Hz observations | 14 / 117 ms | 3 / 25 ms | 100 ms | 48 points | 4 |

All three inward streams first moved and settled on the corresponding input
refresh. The synthetic schedules had no direction reversals. The two
fixed-rate schedules model event delivery at the specified refresh rates.

The warmed growing-capture workload uses 36 vsynced frames at 960 × 672.
These medians of three runs were measured on Apple M1 (OpenGL 4.1 Metal
91.7), native aarch64 release with `graphical,test-support`. The time
columns show mean CPU milliseconds per frame for each phase. Filtering
includes effect surface allocation and its own draw submission. Target
time covers only the allocations in the graphics API. No measured run
compiled a shader. Frame intervals include vsync. GPU execution time is
unavailable.

| Direction and filter | Prepare | Configure | World layers | Filter | Present | Target time | p50 / p95 / p99 | Resolves / targets | Peak MiB |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | --- | --- | ---: |
| Out · Nearest Off | 0.103 | 0.001 | 0.729 | 0.010 | 0.516 | 0.000 | 16.66 / 17.70 / 28.57 | 2 / 0 | 8.4 |
| Out · Linear Off | 0.084 | 0.027 | 0.735 | 0.008 | 0.439 | 0.003 | 16.68 / 18.46 / 29.67 | 2 / 6 | 32.8 |
| Out · Nearest Sharpen | 0.089 | 0.032 | 0.699 | 0.045 | 0.439 | 0.005 | 16.66 / 17.75 / 31.67 | 2 / 8 | 43.3 |
| Out · Nearest Scale3x | 0.082 | 0.023 | 0.631 | 0.102 | 0.432 | 0.004 | 16.66 / 17.78 / 32.66 | 2 / 8 | 77.6 |
| In · Nearest Off | 0.066 | 0.002 | 2.506 | 0.007 | 0.562 | 0.000 | 16.66 / 17.74 / 25.28 | 23 / 0 | 8.4 |
| In · Linear Off | 0.064 | 0.176 | 2.471 | 0.007 | 0.441 | 0.025 | 16.66 / 17.68 / 31.66 | 23 / 66 | 39.4 |
| In · Nearest Sharpen | 0.064 | 0.152 | 2.366 | 0.231 | 0.377 | 0.026 | 16.67 / 17.71 / 31.93 | 23 / 88 | 49.9 |
| In · Nearest Scale3x | 0.053 | 0.153 | 2.461 | 0.636 | 0.333 | 0.027 | 16.67 / 17.66 / 36.29 | 23 / 88 | 84.2 |

The outward hold occurs with Nearest and effects off despite faster
rendering and zero target allocations. Optional filtering amplifies the
allocation and submission costs once wider coverage becomes drawable.

### Complete publication selection

The exact 50 Hz release fixture displays 96% and 92% during the gesture and
88% on the first refresh covering it. It skips zero usable publications and
waits 20 ms for the first wider observation. The steady stream has no
wrong-way steps and its largest visible step is four percentage points.

| Refresh schedule | First outward motion | Last outward request to settle | Longest stationary interval during outward input | Largest outward step | Coalesced steps |
| --- | ---: | ---: | ---: | ---: | ---: |
| One tick per refresh | 1 refresh / 20 ms | 1 / 20 ms | 20 ms | 4 points | 0 |
| 60 Hz with 50 Hz observations | 2 / 34 ms | 2 / 33 ms | 33 ms | 8 points | 2 |
| 120 Hz with 50 Hz observations | 4 / 33 ms | 3 / 25 ms | 33 ms | 12 points | 7 |

All three outward schedules present the latest target on the first refresh
with coverage and skip zero usable publications. Each inward sample is
covered immediately and keeps its four-point step. The synthetic audit
also checks reverse input, fractional accumulation, camera motion while
awaiting coverage and a resize that keeps the previous complete pair.

One additional outward step of test capture made the first covered motion
immediate in the 50 Hz fixture near map fit on both regions. Across three
warmed twelve-refresh runs it increased requested CPU allocation bytes
from 307,464 to 321,088 on Full and from 214,520 to 218,768 on Centered.
Peak retained terrain cell storage was 16,368 and 4,608 bytes respectively
in both variants. Mean preparation was 0.010 versus 0.011 ms on Full and
0.007 ms in both Centered variants. The shipping path captures the requested
view. It keeps the smaller capture during ordinary play and displays each
usable publication as it arrives.

### World filtering cost

For aligned Nearest output, Scale2x and Scale3x can evaluate the ideal
integer enlargement at drawable pixel centers and store only the samples
used by the presentation. The destination remains reusable when the
source grows or shrinks. Linear keeps the bounded intermediate and
interpolates its resolved colors. The larger grid also serves views that
do not meet the direct pass's alignment or size conditions.

At 960 × 672 the audit checked 2,580,480 samples across the two kernels and
regions against independent expectations for both grids. Full-map Scale3x
used a 1984 × 1389 source and a 4096 × 2867 capped intermediate. It differed
from direct ideal sampling at 33,358 positions. Centered Scale3x differed
at 3,126 positions where final Nearest samples tied at texel boundaries.
Scale2x showed zero differences on these two device cases. Both grids
matched their expected samples, including clamped borders.

These are medians of three warmed 36-refresh Apple M1 runs at 960 × 672,
with matching refresh input and projected positions for each pair. CPU
filter time includes the filter draw and its target handling. Frame
intervals include vsync. GPU execution timestamps are unavailable.

| Workload | Filtered megapixels, capped → direct | Targets, capped → direct | Filter ms, capped → direct | Peak MiB, capped → direct | p50 / p95 / p99, capped → direct |
| --- | ---: | ---: | ---: | ---: | --- |
| Out · Scale2x | 36.59 → 10.07 | 72 → 62 | 0.410 → 0.186 | 74.9 → 41.9 | 16.67 / 19.35 / 24.03 → 16.66 / 18.68 / 20.17 |
| Out · Scale3x | 64.88 → 11.61 | 72 → 56 | 0.593 → 0.151 | 84.3 → 42.0 | 16.67 / 23.81 / 27.70 → 16.67 / 18.65 / 27.10 |
| In · Scale2x | 43.97 → 12.51 | 88 → 76 | 0.437 → 0.178 | 81.5 → 41.9 | 16.67 / 24.93 / 36.52 → 16.66 / 18.58 / 31.64 |
| In · Scale3x | 81.50 → 14.84 | 88 → 68 | 0.660 → 0.147 | 84.3 → 42.0 | 16.68 / 25.10 / 39.18 → 16.67 / 18.55 / 32.10 |
| Fit idle · Scale2x | 0 → 0 | 0 → 0 | 0.010 → 0.011 | 74.7 → 35.1 | 16.68 / 18.61 / 18.65 → 16.64 / 18.63 / 18.71 |
| Fit idle · Scale3x | 0 → 0 | 0 → 0 | 0.010 → 0.012 | 77.5 → 35.2 | 16.70 / 18.55 / 18.64 → 16.65 / 18.66 / 18.84 |

The sweeps compiled zero shaders after warm-up. Some direct runs spent
more time in world layers or final submission despite lower filter work.
Idle retained output reuses both grids without filtering. Its CPU timings
are comparable within the measured run variation.

A separate active-rectangle trial alternated four shapes drawn from the
same generated source and checked the clamped Linear edges after shrinking
and growing. Keeping a 1920 × 1344 backing removed 24 replacements per run
and reduced median CPU submission from 1.957 to 1.009 ms per frame. The
trial holds that full backing even for a 640 × 448 active rectangle.
Shipping uses the exact drawable-sized cache for Nearest, where the output
grid stays fixed across ordinary zoom. The larger reuse experiment remains
in the audit pending comparable gains on a production workload that needs
changing Linear output extents.


### Refactoring 05 qualification and rollback

The qualification uses implementation revision `63a632c7fbc8` and the locked
dependencies. The audit binaries are release builds with
`graphical,test-support`. The desktop build is aarch64 on Apple M1 with
OpenGL 4.1 Metal 91.7. The WASM build targets `wasm32-unknown-unknown`;
Chromium 160.0.8195.19 runs it headlessly through ANGLE Vulkan SwiftShader.
Chromium reports an 8192-pixel device texture limit. The renderer caps
owned texture dimensions at 4096 pixels and backing at 128 MiB. Browser
frame intervals measure emulated graphics and browser frame scheduling.
GPU timestamps, physical browser GPUs and other browser engines are
outside this run.

The desktop hardware check is available from the repository root.

```sh
cargo run --locked --release --features graphical,test-support --example render_audit -- --wheel-device
```

The physical wheel on the Apple M1 desktop registered both directions in
the authored mission. The completed run sampled 57 outward and 52 inward
events. Outward motion first appeared one refresh after input (17 ms).
Inward motion first appeared on the input refresh. It skipped zero usable
publications in either direction. The largest observed steps were eight
points outward and four inward. Intervals between physical inputs and time
at a zoom endpoint vary with the gesture.

The headless Chromium audit dispatches wheel events on the canvas and
checks the same accumulator and publication selection. Deterministic
60 Hz and 120 Hz schedules with 50 Hz observations remain part of the
ordinary audit. The window matrix exercises both regions across seven
point sizes and both drawable densities, including fractional zoom,
50%, 100%, 115% and 150% UI scales, and both radar corners. The matrix
checked 25,617 unambiguous samples and 5,239 boundary samples outside
timed runs.

The ordinary audit also follows the pause controller's Graphics menu to
the battlefield. All four Pixel Filter choices change the generated
battlefield at the desktop default window size. The screen audit checks
choices on the Graphics page before resume and compares production panels,
menus, dialogs, cutscenes and fades against an independent output reference.
The Extended pair survives mode switches and desktop preference reload.
The final picture audit checked 282
compositions, including the placement footprint in the world pass and
the free cursor after the display effect. Nearest presentation uses a
high-precision shader that snaps to the selected texel center. This
keeps the browser fallback aligned with the independent filter grid.

Recovery tests exercise shader, allocation, texture-limit and context
failures while the scene is zooming and partially faded. A failed optional
HUD or display stage retains its preference and uses a warning reachable
in Graphics. The recovery audit redraws the pinned publication with Classic
and checks the same palette step after releasing the original targets.
The workload audit measures GPU submissions and transfers with readback
outside the timed runs. Provenance checks use the repository's public
source policy. These runs use generated fixtures and no local packs.

The final qualification repeated the Scale3x comparisons with the same
36-refresh input at 960 × 672. The table uses the medians of three warmed
runs. Each cell shows capped output followed by the drawable cache.

| Device and workload | CPU prep / layers / filter / submit ms | Frame p50 / p95 / p99 ms | Target allocations | Peak MiB |
| --- | --- | --- | ---: | ---: |
| Apple M1 · Outward | 0.055 / 2.388 / 0.618 / 0.287 → 0.052 / 2.148 / 0.136 / 0.307 | 16.67 / 18.87 / 28.97 → 16.66 / 17.68 / 21.43 | 72 → 56 | 84.3 → 42.0 |
| Apple M1 · Inward | 0.051 / 2.422 / 0.633 / 0.374 → 0.056 / 2.531 / 0.138 / 0.359 | 16.66 / 17.76 / 38.10 → 16.66 / 17.70 / 29.98 | 88 → 68 | 84.3 → 42.0 |
| Apple M1 · Fit idle | 0.002 / 0.003 / 0.009 / 0.481 → 0.003 / 0.003 / 0.010 / 0.478 | 16.65 / 17.69 / 17.80 → 16.66 / 17.68 / 17.79 | 0 → 0 | 77.5 → 35.2 |
| Chromium SwiftShader · Outward | 0.083 / 2.722 / 0.000 / 0.056 → 0.083 / 2.444 / 0.000 / 0.056 | 23.00 / 275.00 / 307.00 → 21.00 / 95.00 / 125.00 | 72 → 56 | 84.3 → 42.0 |
| Chromium SwiftShader · Inward | 0.056 / 3.361 / 0.000 / 0.056 → 0.028 / 2.833 / 0.000 / 0.056 | 35.00 / 344.00 / 365.00 → 38.00 / 88.00 / 125.00 | 88 → 68 | 84.3 → 42.0 |
| Chromium SwiftShader · Fit idle | 0.000 / 0.000 / 0.028 / 0.083 → 0.000 / 0.000 / 0.000 / 0.083 | 19.00 / 21.00 / 23.00 → 17.00 / 21.00 / 21.00 | 0 → 0 | 77.5 → 35.2 |

The Scale3x profiles compiled zero shaders and uploaded zero textures in
all measured runs. The outward sweeps submitted 18 world color resolves,
288,320 terrain quads, 33 sprite quads and 72 HUD group draws per run.
The drawable cache reduced filtered pixels from 64.88 million to 11.61
million on that sweep. At fit, both cached paths needed zero new world
filter passes after warm-up. Chromium measures elapsed time at millisecond
resolution, which can round an individual CPU phase to zero.

The wheel decision is independent of the filters and is isolated in the
implementation commit `b8c35b0`. The fixture in
`examples/render_audit/zoom.rs` can exercise either decision. The bounded
world pass is retained through `Chain::apply_world`, and failure of the
drawable optimization falls back to it. The HUD allocation test exercises
the direct indexed overlays through the optional group bypass. The two
graphics preferences remain independent of those choices.
