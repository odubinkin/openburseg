# Incremental terrain scrolling (K)

This review supersedes the deferral of K in [the previous performance
review](performance-results.md). The starting tree was `febab70`.
The final renderer is `f64619f`. Measurements use the [baseline environment](performance-baseline.md)
and [synthetic comparison driver](../../tools/performance/README.md).
The original dev is `96780d5b304d4b15fc2874ea44e2acad72fc4324`.
The published release and matching local tag were v0.5.0
(`4665c67359008080748938772810f8c95584ec60`).

## Results and trade-offs

In the paired mixed path the renderer submitted 7,945 terrain quads
instead of 76,112 over 36 frames. Median terrain time fell from 0.848 to
0.177 ms on native and 0.255 to 0.048 ms on web. Without the terrain
timer, the complete layer call fell from 1.464 to 0.665 ms on native
and 0.275 to 0.103 ms on web. The mean refresh interval stayed close to
16.65 ms. This is a reduction in render work at the measured refresh
rate. It does not establish a higher maximum FPS or lower GPU power.

Retain K with a small measured cost on web. In stationary Combat and
Fade the web layer call rose by about 8 microseconds per frame. An
additional five runs measured 0.073 to 0.085 ms for Combat and 0.069 to
0.077 ms for Fade. These cases still resolve the world with the extra
terrain address transform. The measurements do not isolate the cost of
each shader operation. The paired mean display interval remained
16.66 ms for each case, and p95 changed by at most 0.04 ms. The roughly
172 microseconds saved per mixed scroll frame and unchanged surface
allocation justify that trade-off on this device. Recheck on hardware
WebGL before generalizing.

Keep the outliers in the tables. In the second native time series,
22 of 180 Resize intervals exceeded 23 ms on K5 versus one in the first
series. A separate five-run repeat measured Resize p95 of 18.55 ms
before and 18.30 ms after, and Classic p99 of 18.78 and 18.54 ms.
Web Open in the dedicated continuous scroll case had three intervals
over 23 ms in the second series, zero in the first. Web Classic on K4
had one 138 ms interval. Final web Classic p99 was 18.66 ms in both
builds in the time comparison. Tail variation remains unexplained.

## Implementation and limits

* K0 `250a59a` separates terrain time from the rest of the renderer.
  Two renderers preserve an uninterrupted scrolling history and a forced
  full redraw in the same process. Comparisons happen after timing.
* K1 `ce8a275` keeps the indexed surface when the Classic camera moves
  inside a fixed wider projection with unchanged cells and source images.
  The mixed scroll path fell from 76,112 to 45,872 submitted quads.
  The geometric upper bound assumed every fixed view had identical
  captured contents. The renderer checks those contents before reuse.
* K2 `5bdc6aa` maps whole 8×8 tiles by world position modulo the existing
  texture dimensions. At integer magnification the surface can store
  one texel per source pixel with enough space for partially visible edge
  tiles. The resolve shader wraps the terrain coordinates while preserving
  normal sprite sampling, priority and palette handling. No extra render
  target or screen-sized copy is needed. Readback unwraps the index layer
  on the CPU independently of the shader.
* K3 `4fd84a9` checks the captured cell pattern in the overlap. A bank
  change also triggers comparison of the packed source pixels, including
  the radar marker and missing dust. Exposed and modified tiles repaint
  their opaque backdrop before any overlay. The code still visits the
  captured grid to identify changes. Submission savings do not imply
  proportional savings in frame time.
* K4 `de69c9d` rebuilds on jumps with no overlap, scale or resource
  changes. A fractional source origin or magnification, a target without
  enough space or non-tile-aligned dimensions uses the full batch path.
  The same applies to unpainted holes in audit fixtures. Resetting the
  renderer recreates the cache. Independent full redraws bypass
  both the ring and opaque foreground culling in comparisons.
* K5 `f64619f` fixes two regressions found outside the scroll cases.
  K4 discarded full batches on every resize, causing 2,214,144 extra
  tile visits per resize run and increasing web layer time from 0.248
  to 2.063 ms. Only a partial ring batch is discarded now. K4 also
  submitted 240 terrain quads during stationary combat despite identical
  visible tiles. Stationary scenes now keep full batch equality until
  camera movement begins. Entering the ring costs one complete build.
  A subsequent stop keeps the ring and checks individual changes.
  The final warmed resize run had zero terrain visits and stationary
  combat had zero terrain submissions on both targets.

For rollback use individual reverts in reverse order K5 through K1.
K0 can stay for measurements. The dirty scenario was introduced with K3.
Keep a copy of that observer if measuring intermediate reverts.

## Verification

The release driver checked 92,424 main and 219 edge records per backend
for each of K1 through K5. The combined revision also matched the 240
scheduled route records. The final comparison checked both stable
captures and dev. A temporary GitHub API rate limit during K4 was
covered by the public latest-release redirect and a subsequent API
recheck. The tag did not change.

Each additional scroll or dirty comparison checks 144 presentations
twice per backend against release and dev, with a direct byte comparison
against an independent full redraw. Repeated presentations are counted
separately. The device audits compare indexed terrain, sprites and
resolved color, including 24 observations with seam crossings, a
fractional origin, changing dimensions, different scales, replacement of
synthetic terrain bytes and simulated context loss. Device recovery is
fault injection. Physical GPU failure and other drivers remain untested.

The final suite passed 1,045 top-level tests (18 marked ignored), plus
13 render audit tests and two Python comparison tests. This count excludes
a filtered child run launched by the host suite. Both production binaries
passed Cargo check with graphical enabled and test support disabled.
Formatting checks covered the changed Rust files.

## Reading the results

Use the commands in the driver README with the revisions below. Use the
final driver to reproduce the changing overlays. For each paired input
run final, baseline, baseline, final, keeping separate logs. Each launch
warms up once and measures five runs. Paired tables pool ten runs per
build. Land and Layers are medians of run means in milliseconds. The
remaining columns give median terrain submissions per 36 frames, peak
tracked surface bytes and the mean, p95 and p99 for 360 complete refresh
intervals in milliseconds. Late counts include any interval over 1/60 s,
including clock jitter. The tables retain outliers.

The scroll table compares against pre-K. The dirty table isolates the
improvement over the static K2 ring. Open and Partial in these two tables
are continuous diagonal paths. Their warmed runs retain the last view
of the preceding run. This explains why fewer tiles are submitted than
in a cold model. The time table uses the original R1–R3 paths, including
corner jumps for Open and Partial, without the per-landscape timer.
Its baseline is `2709393`, the same production renderer as pre-K.
Measurements were serialized separately from functional checks.
GPU timestamps and power measurements were unavailable. Chromium used
software SwiftShader. Only a 60 Hz display was available.

## Isolated steps

Median of five warmed 36-frame run means in ms per frame, with range.
K4 and K5 use the first series from each paired experiment. Terrain counts are median batch
totals. Dev is 96780d5. The static sequence starts at K0. The changing
overlay workload starts at K2. Compare only within one input and backend.

| Input | Backend | Step | Land | Range | Δ prior | Δ dev | Quads |
|---|---|---|---:|---:|---:|---:|---:|
| scroll Scroll | native | K0 | 0.858 | 0.639–0.939 | — | -0.553 (-39.2%) | 76112 |
| scroll Scroll | native | K1 | 0.507 | 0.393–0.562 | -0.351 (-41.0%) | -0.904 (-64.1%) | 45872 |
| scroll Scroll | native | K2 | 0.143 | 0.125–0.201 | -0.363 (-71.7%) | -1.268 (-89.8%) | 7945 |
| scroll Scroll | native | K3 | 0.096 | 0.063–0.173 | -0.047 (-32.7%) | -1.315 (-93.2%) | 7945 |
| scroll Scroll | native | K4 | 0.166 | 0.129–0.186 | +0.069 (+71.6%) | -1.245 (-88.3%) | 7945 |
| scroll Scroll | native | K5 | 0.160 | 0.136–0.185 | -0.006 (-3.5%) | -1.251 (-88.7%) | 7945 |
| scroll Classic | native | K0 | 0.554 | 0.490–0.613 | — | -0.361 (-39.5%) | 33942 |
| scroll Classic | native | K1 | 0.575 | 0.525–0.621 | +0.021 (+3.8%) | -0.340 (-37.2%) | 33942 |
| scroll Classic | native | K2 | 0.329 | 0.171–0.380 | -0.245 (-42.7%) | -0.585 (-64.0%) | 5605 |
| scroll Classic | native | K3 | 0.241 | 0.191–0.316 | -0.089 (-27.0%) | -0.674 (-73.7%) | 5605 |
| scroll Classic | native | K4 | 0.285 | 0.190–0.347 | +0.044 (+18.3%) | -0.630 (-68.9%) | 5605 |
| scroll Classic | native | K5 | 0.303 | 0.275–0.355 | +0.019 (+6.6%) | -0.611 (-66.8%) | 5605 |
| scroll Open | native | K0 | 1.073 | 0.884–1.107 | — | -0.778 (-42.0%) | 93669 |
| scroll Open | native | K1 | 1.099 | 0.914–1.231 | +0.026 (+2.4%) | -0.752 (-40.6%) | 93669 |
| scroll Open | native | K2 | 0.288 | 0.240–0.316 | -0.811 (-73.8%) | -1.563 (-84.4%) | 2005 |
| scroll Open | native | K3 | 0.244 | 0.134–0.304 | -0.044 (-15.1%) | -1.607 (-86.8%) | 2005 |
| scroll Open | native | K4 | 0.296 | 0.217–0.304 | +0.052 (+21.1%) | -1.555 (-84.0%) | 2005 |
| scroll Open | native | K5 | 0.292 | 0.270–0.339 | -0.004 (-1.4%) | -1.559 (-84.2%) | 2005 |
| scroll Partial | native | K0 | 1.019 | 0.939–1.240 | — | -0.819 (-44.6%) | 93669 |
| scroll Partial | native | K1 | 1.069 | 0.946–1.186 | +0.050 (+4.9%) | -0.769 (-41.8%) | 93669 |
| scroll Partial | native | K2 | 0.298 | 0.246–0.311 | -0.771 (-72.1%) | -1.540 (-83.8%) | 2005 |
| scroll Partial | native | K3 | 0.299 | 0.262–0.316 | +0.001 (+0.3%) | -1.539 (-83.7%) | 2005 |
| scroll Partial | native | K4 | 0.301 | 0.273–0.334 | +0.002 (+0.6%) | -1.537 (-83.6%) | 2005 |
| scroll Partial | native | K5 | 0.294 | 0.281–0.338 | -0.007 (-2.3%) | -1.544 (-84.0%) | 2005 |
| scroll Scroll | web | K0 | 0.260 | 0.256–0.265 | — | -0.360 (-58.1%) | 76112 |
| scroll Scroll | web | K1 | 0.152 | 0.150–0.188 | -0.109 (-41.8%) | -0.469 (-75.6%) | 45872 |
| scroll Scroll | web | K2 | 0.045 | 0.043–0.060 | -0.107 (-70.4%) | -0.576 (-92.8%) | 7945 |
| scroll Scroll | web | K3 | 0.050 | 0.046–0.057 | +0.006 (+12.4%) | -0.570 (-91.9%) | 7945 |
| scroll Scroll | web | K4 | 0.048 | 0.046–0.056 | -0.002 (-4.1%) | -0.573 (-92.2%) | 7945 |
| scroll Scroll | web | K5 | 0.049 | 0.045–0.051 | +0.001 (+1.2%) | -0.572 (-92.1%) | 7945 |
| scroll Classic | web | K0 | 0.142 | 0.139–0.148 | — | -0.166 (-54.0%) | 33942 |
| scroll Classic | web | K1 | 0.142 | 0.136–0.147 | +0.000 (+0.1%) | -0.166 (-54.0%) | 33942 |
| scroll Classic | web | K2 | 0.064 | 0.060–0.071 | -0.077 (-54.7%) | -0.244 (-79.2%) | 5605 |
| scroll Classic | web | K3 | 0.066 | 0.060–0.068 | +0.002 (+3.5%) | -0.242 (-78.4%) | 5605 |
| scroll Classic | web | K4 | 0.061 | 0.061–0.064 | -0.005 (-7.5%) | -0.247 (-80.1%) | 5605 |
| scroll Classic | web | K5 | 0.064 | 0.060–0.065 | +0.003 (+4.3%) | -0.244 (-79.2%) | 5605 |
| scroll Open | web | K0 | 0.343 | 0.340–0.344 | — | -0.446 (-56.6%) | 93669 |
| scroll Open | web | K1 | 0.329 | 0.320–0.334 | -0.014 (-4.1%) | -0.460 (-58.3%) | 93669 |
| scroll Open | web | K2 | 0.059 | 0.057–0.062 | -0.269 (-82.0%) | -0.730 (-92.5%) | 2005 |
| scroll Open | web | K3 | 0.066 | 0.064–0.069 | +0.007 (+11.2%) | -0.723 (-91.6%) | 2005 |
| scroll Open | web | K4 | 0.061 | 0.058–0.063 | -0.005 (-6.9%) | -0.728 (-92.2%) | 2005 |
| scroll Open | web | K5 | 0.064 | 0.063–0.069 | +0.003 (+4.1%) | -0.725 (-91.9%) | 2005 |
| scroll Partial | web | K0 | 0.344 | 0.339–0.353 | — | -0.443 (-56.3%) | 93669 |
| scroll Partial | web | K1 | 0.341 | 0.338–0.347 | -0.002 (-0.7%) | -0.445 (-56.6%) | 93669 |
| scroll Partial | web | K2 | 0.060 | 0.058–0.062 | -0.282 (-82.5%) | -0.727 (-92.4%) | 2005 |
| scroll Partial | web | K3 | 0.066 | 0.064–0.071 | +0.006 (+9.7%) | -0.721 (-91.6%) | 2005 |
| scroll Partial | web | K4 | 0.064 | 0.060–0.066 | -0.002 (-2.5%) | -0.722 (-91.9%) | 2005 |
| scroll Partial | web | K5 | 0.065 | 0.063–0.072 | +0.001 (+1.7%) | -0.721 (-91.7%) | 2005 |
| dirty Scroll | native | K2 | 0.689 | 0.566–0.778 | — | -0.595 (-46.4%) | 53512 |
| dirty Scroll | native | K3 | 0.276 | 0.218–0.325 | -0.413 (-59.9%) | -1.009 (-78.5%) | 8231 |
| dirty Scroll | native | K4 | 0.231 | 0.192–0.330 | -0.045 (-16.4%) | -1.054 (-82.0%) | 8231 |
| dirty Scroll | native | K5 | 0.301 | 0.244–0.354 | +0.070 (+30.2%) | -0.984 (-76.6%) | 8231 |
| dirty Classic | native | K2 | 0.513 | 0.469–0.551 | — | -0.276 (-35.0%) | 25100 |
| dirty Classic | native | K3 | 0.389 | 0.340–0.405 | -0.124 (-24.2%) | -0.401 (-50.8%) | 5835 |
| dirty Classic | native | K4 | 0.409 | 0.348–0.419 | +0.020 (+5.2%) | -0.381 (-48.2%) | 5835 |
| dirty Classic | native | K5 | 0.417 | 0.297–0.433 | +0.008 (+2.0%) | -0.373 (-47.2%) | 5835 |
| dirty Open | native | K2 | 1.051 | 0.825–1.244 | — | -0.786 (-42.8%) | 93741 |
| dirty Open | native | K3 | 0.489 | 0.401–0.583 | -0.561 (-53.4%) | -1.347 (-73.4%) | 2997 |
| dirty Open | native | K4 | 0.526 | 0.439–0.564 | +0.037 (+7.6%) | -1.310 (-71.3%) | 2997 |
| dirty Open | native | K5 | 0.489 | 0.481–0.575 | -0.037 (-7.0%) | -1.347 (-73.4%) | 2997 |
| dirty Partial | native | K2 | 1.086 | 1.003–1.256 | — | -0.780 (-41.8%) | 93741 |
| dirty Partial | native | K3 | 0.487 | 0.445–0.556 | -0.599 (-55.1%) | -1.378 (-73.9%) | 2997 |
| dirty Partial | native | K4 | 0.490 | 0.455–0.595 | +0.003 (+0.6%) | -1.375 (-73.7%) | 2997 |
| dirty Partial | native | K5 | 0.498 | 0.456–0.595 | +0.008 (+1.6%) | -1.368 (-73.3%) | 2997 |
| dirty Scroll | web | K2 | 0.209 | 0.200–0.231 | — | -0.458 (-68.7%) | 53512 |
| dirty Scroll | web | K3 | 0.107 | 0.099–0.133 | -0.102 (-48.7%) | -0.560 (-83.9%) | 8231 |
| dirty Scroll | web | K4 | 0.108 | 0.104–0.129 | +0.001 (+0.5%) | -0.559 (-83.8%) | 8231 |
| dirty Scroll | web | K5 | 0.111 | 0.108–0.127 | +0.003 (+2.6%) | -0.557 (-83.4%) | 8231 |
| dirty Classic | web | K2 | 0.126 | 0.122–0.131 | — | -0.192 (-60.4%) | 25100 |
| dirty Classic | web | K3 | 0.087 | 0.084–0.099 | -0.039 (-30.9%) | -0.231 (-72.6%) | 5835 |
| dirty Classic | web | K4 | 0.087 | 0.084–0.093 | -0.001 (-0.6%) | -0.232 (-72.8%) | 5835 |
| dirty Classic | web | K5 | 0.090 | 0.089–0.101 | +0.003 (+3.8%) | -0.228 (-71.7%) | 5835 |
| dirty Open | web | K2 | 0.364 | 0.361–0.368 | — | -0.454 (-55.5%) | 93741 |
| dirty Open | web | K3 | 0.135 | 0.133–0.141 | -0.230 (-63.0%) | -0.684 (-83.5%) | 2997 |
| dirty Open | web | K4 | 0.143 | 0.135–0.147 | +0.008 (+6.2%) | -0.675 (-82.5%) | 2997 |
| dirty Open | web | K5 | 0.143 | 0.141–0.148 | -0.000 (-0.2%) | -0.676 (-82.5%) | 2997 |
| dirty Partial | web | K2 | 0.363 | 0.362–0.366 | — | -0.473 (-56.6%) | 93741 |
| dirty Partial | web | K3 | 0.137 | 0.132–0.144 | -0.225 (-62.1%) | -0.698 (-83.6%) | 2997 |
| dirty Partial | web | K4 | 0.143 | 0.139–0.146 | +0.006 (+4.3%) | -0.692 (-82.8%) | 2997 |
| dirty Partial | web | K5 | 0.145 | 0.140–0.146 | +0.002 (+1.5%) | -0.690 (-82.6%) | 2997 |

## Paired scroll runs against `febab70`

| Backend | Input | Land before | Land final | Change | Quads | Target bytes | Mean | p95 | p99 | Late |
|---|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| native | Scroll | 0.848 | 0.177 | -0.672 (-79.1%) | 76112 → 7945 | 8790276 → 8790276 | 16.65 → 16.65 | 18.55 → 18.26 | 18.79 → 21.85 | 172 → 182 |
| native | Classic | 0.561 | 0.308 | -0.253 (-45.0%) | 33942 → 5605 | 8790276 → 8790276 | 16.64 → 16.65 | 18.55 → 18.25 | 19.02 → 18.70 | 169 → 173 |
| native | Open | 1.024 | 0.318 | -0.706 (-69.0%) | 93669 → 2005 | 8790276 → 8790276 | 16.65 → 16.65 | 18.52 → 18.19 | 19.10 → 18.78 | 170 → 171 |
| native | Partial | 1.058 | 0.301 | -0.757 (-71.6%) | 93669 → 2005 | 8790276 → 8790276 | 16.65 → 16.65 | 18.23 → 18.31 | 18.64 → 18.67 | 178 → 181 |
| web | Scroll | 0.255 | 0.048 | -0.207 (-81.1%) | 76112 → 7945 | 8790276 → 8790276 | 16.65 → 16.65 | 18.27 → 18.40 | 18.55 → 18.69 | 135 → 148 |
| web | Classic | 0.143 | 0.063 | -0.081 (-56.3%) | 33942 → 5605 | 8790276 → 8790276 | 16.65 → 16.66 | 18.14 → 18.34 | 18.48 → 18.50 | 134 → 134 |
| web | Open | 0.322 | 0.064 | -0.258 (-80.1%) | 93669 → 2005 | 8790276 → 8790276 | 16.65 → 17.26 | 18.14 → 18.34 | 18.48 → 20.70 | 140 → 132 |
| web | Partial | 0.325 | 0.066 | -0.260 (-79.8%) | 93669 → 2005 | 8790276 → 8790276 | 16.65 → 16.66 | 18.25 → 18.30 | 18.50 → 18.64 | 140 → 137 |

## Paired dirty runs against `5bdc6aa`

| Backend | Input | Land before | Land final | Change | Quads | Target bytes | Mean | p95 | p99 | Late |
|---|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| native | Scroll | 0.625 | 0.298 | -0.326 (-52.2%) | 53512 → 8231 | 8790276 → 8790276 | 16.65 → 16.65 | 18.33 → 18.65 | 19.55 → 26.73 | 174 → 178 |
| native | Classic | 0.528 | 0.391 | -0.137 (-25.9%) | 25100 → 5835 | 8790276 → 8790276 | 16.65 → 16.66 | 18.59 → 18.59 | 18.82 → 21.52 | 174 → 183 |
| native | Open | 1.080 | 0.492 | -0.588 (-54.5%) | 93741 → 2997 | 8790276 → 8790276 | 16.65 → 16.65 | 18.23 → 18.48 | 18.65 → 18.73 | 183 → 181 |
| native | Partial | 1.088 | 0.500 | -0.587 (-54.0%) | 93741 → 2997 | 8790276 → 8790276 | 16.65 → 16.64 | 18.26 → 18.43 | 18.66 → 18.74 | 180 → 173 |
| web | Scroll | 0.210 | 0.110 | -0.100 (-47.6%) | 53512 → 8231 | 8790276 → 8790276 | 16.65 → 16.70 | 18.43 → 18.51 | 18.75 → 23.40 | 139 → 135 |
| web | Classic | 0.131 | 0.090 | -0.041 (-31.4%) | 25100 → 5835 | 8790276 → 8790276 | 16.70 → 16.66 | 18.53 → 18.34 | 19.53 → 18.52 | 148 → 133 |
| web | Open | 0.369 | 0.143 | -0.226 (-61.2%) | 93741 → 2997 | 8790276 → 8790276 | 16.72 → 16.65 | 18.58 → 18.24 | 18.77 → 18.62 | 148 → 144 |
| web | Partial | 0.370 | 0.144 | -0.226 (-61.1%) | 93741 → 2997 | 8790276 → 8790276 | 16.65 → 16.70 | 18.25 → 18.55 | 18.58 → 18.70 | 146 → 144 |

## Paired time runs against `2709393`

| Backend | Input | Layers before | Layers final | Change | Quads | Target bytes | Mean | p95 | p99 | Late |
|---|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| native | Idle | 0.002 | 0.003 | +0.001 (+50.0%) | 0 → 0 | 8790276 → 8790276 | 16.64 → 16.65 | 18.53 → 18.51 | 18.74 → 18.72 | 187 → 176 |
| native | Scroll | 1.464 | 0.665 | -0.798 (-54.5%) | 76112 → 7945 | 8790276 → 8790276 | 16.66 → 16.65 | 18.45 → 18.59 | 18.73 → 18.73 | 177 → 176 |
| native | Combat | 0.712 | 0.732 | +0.021 (+3.0%) | 0 → 0 | 8790276 → 8790276 | 16.65 → 16.65 | 18.49 → 18.65 | 18.72 → 20.04 | 188 → 172 |
| native | Hud | 0.026 | 0.028 | +0.002 (+9.8%) | 0 → 0 | 8790276 → 8790276 | 16.66 → 16.65 | 18.50 → 18.64 | 18.77 → 18.76 | 184 → 175 |
| native | Radar | 0.022 | 0.027 | +0.005 (+22.7%) | 0 → 0 | 8790276 → 8790276 | 16.65 → 16.65 | 18.49 → 18.61 | 18.75 → 18.76 | 180 → 182 |
| native | Fade | 0.414 | 0.413 | -0.001 (-0.1%) | 0 → 0 | 8790276 → 8790276 | 16.66 → 16.65 | 18.53 → 18.56 | 18.90 → 18.72 | 174 → 173 |
| native | Fit | 0.003 | 0.003 | +0.000 (+0.0%) | 0 → 0 | 8790276 → 8790276 | 16.65 → 16.66 | 18.67 → 18.48 | 26.78 → 24.85 | 178 → 180 |
| native | Resize | 1.917 | 1.835 | -0.082 (-4.3%) | 63432 → 63432 | 4077892 → 4077892 | 16.65 → 16.70 | 18.61 → 26.12 | 18.77 → 28.14 | 172 → 190 |
| native | Classic | 1.180 | 0.888 | -0.292 (-24.8%) | 33942 → 5605 | 8790276 → 8790276 | 16.64 → 16.63 | 18.51 → 18.67 | 18.86 → 26.75 | 186 → 187 |
| native | Hidden | 1.431 | 0.671 | -0.760 (-53.1%) | 76112 → 7945 | 8790276 → 8790276 | 16.65 → 16.65 | 18.62 → 18.41 | 19.03 → 18.81 | 181 → 187 |
| native | Partial | 1.471 | 0.705 | -0.766 (-52.1%) | 76112 → 7945 | 8790276 → 8790276 | 16.65 → 16.65 | 18.62 → 18.57 | 18.78 → 19.15 | 176 → 185 |
| native | Open | 1.405 | 0.703 | -0.702 (-50.0%) | 76112 → 7945 | 8790276 → 8790276 | 16.65 → 16.65 | 18.63 → 18.41 | 19.92 → 18.78 | 177 → 181 |
| web | Idle | 0.002 | 0.002 | +0.000 (+0.0%) | 0 → 0 | 8790276 → 8790276 | 16.79 → 16.66 | 18.50 → 18.32 | 18.68 → 18.66 | 153 → 161 |
| web | Scroll | 0.275 | 0.103 | -0.172 (-62.5%) | 76112 → 7945 | 8790276 → 8790276 | 16.66 → 16.66 | 18.32 → 18.37 | 18.66 → 18.66 | 160 → 143 |
| web | Combat | 0.069 | 0.077 | +0.008 (+11.6%) | 0 → 0 | 8790276 → 8790276 | 16.66 → 16.66 | 18.36 → 18.35 | 18.70 → 18.69 | 165 → 150 |
| web | Hud | 0.011 | 0.012 | +0.001 (+4.3%) | 0 → 0 | 8790276 → 8790276 | 16.66 → 16.66 | 18.29 → 18.21 | 18.66 → 18.46 | 168 → 155 |
| web | Radar | 0.012 | 0.011 | -0.001 (-8.3%) | 0 → 0 | 8790276 → 8790276 | 16.66 → 16.66 | 18.50 → 18.47 | 18.65 → 18.64 | 160 → 150 |
| web | Fade | 0.067 | 0.075 | +0.008 (+11.9%) | 0 → 0 | 8790276 → 8790276 | 16.66 → 16.66 | 18.38 → 18.42 | 18.64 → 18.63 | 151 → 145 |
| web | Fit | 0.002 | 0.002 | -0.001 (-25.0%) | 0 → 0 | 8790276 → 8790276 | 16.66 → 16.66 | 18.45 → 18.36 | 18.63 → 18.61 | 148 → 146 |
| web | Resize | 0.255 | 0.263 | +0.009 (+3.3%) | 63432 → 63432 | 4077892 → 4077892 | 16.66 → 16.66 | 18.32 → 18.41 | 18.56 → 18.58 | 143 → 152 |
| web | Classic | 0.159 | 0.089 | -0.069 (-43.5%) | 33942 → 5605 | 8790276 → 8790276 | 16.65 → 16.65 | 18.36 → 18.32 | 18.66 → 18.66 | 149 → 141 |
| web | Hidden | 0.279 | 0.092 | -0.187 (-67.0%) | 76112 → 7945 | 8790276 → 8790276 | 16.66 → 16.65 | 18.21 → 18.45 | 18.52 → 18.67 | 164 → 143 |
| web | Partial | 0.284 | 0.095 | -0.189 (-66.7%) | 76112 → 7945 | 8790276 → 8790276 | 18.13 → 16.65 | 22.21 → 18.52 | 53.03 → 19.86 | 193 → 145 |
| web | Open | 0.287 | 0.093 | -0.194 (-67.6%) | 76112 → 7945 | 8790276 → 8790276 | 16.69 → 16.65 | 18.23 → 18.31 | 19.26 → 18.56 | 174 → 151 |
