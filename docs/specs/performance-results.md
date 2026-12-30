# Performance review

K was subsequently implemented and measured in the [incremental scrolling review](performance-scrolling.md).

The final production code is `2709393`. The subsequent `b827e92` changes only
the host save fixture. Compare against original dev
`96780d5b304d4b15fc2874ea44e2acad72fc4324` for time and published stable
v0.5.0 (`4665c67359008080748938772810f8c95584ec60`) for correctness.
The release metadata and local tag agreed before and after final comparison.
See the [baseline and machine details](performance-baseline.md),
[simulation decisions](performance-simulation.md) and
[commands and inputs](../../tools/performance/README.md). Use the driver
at `2709393` with each revision. For the alternating series run time mode
in the order given below on a quiet machine, retaining each log separately.

## Findings

At capacity the average tick fell by 42.4% on native and 46.8% on web.
All ticks in the alternating series met their deadlines. Mean scroll interval stayed near
16.65 ms on native and fell from 18.47 to 17.00 ms on web. The initial
dev series and the alternating series show substantial variation on web.
Use paired measurements for comparisons. One native S1mid tick missed
its deadline in the earlier G series. This did not recur in either order.

The 1.443 ms native and 0.472 ms web readings after F time only the call
to `render_faded` in [the workload](../../examples/render_audit/workloads.rs).
Filtering, final composition and waiting for the next frame occur outside
that interval. Backends can defer work or wait at different points.
There are no GPU timestamps to attribute the difference. Both submitted
76,112 terrain quads. Delivery in that series was 60.08 Hz on native and
56.32 Hz in software Chromium. Layer timings cannot predict relative FPS.

Individual slow frames remain. In the first paired series native Combat
p99 rose from 18.78 to 26.92 ms. In the reverse order it fell from
18.64 to 18.54 ms. Web Combat peaked at 108.73 ms in series one and
18.72 ms in series two. Web Open p99 improved from 21.85 to 18.90 ms
in series one and rose from 24.64 to 55.55 ms in series two. Keep those
outliers in the totals. Their cause is unresolved. Web Classic mean rose
1% overall and its p99 was lower in each separate pair. No consistent
tail penalty was apparent across both orders for these cases.

## Decisions and rollback

* Retain A–E and H for the reasons in the simulation report. The shared
  mission supports field access and mutation through dereferencing.
  Direct assignment of a MissionDefinition now requires conversion with
  `.into()`. Cloning the field shares its contents until mutation.
  The save representation remains unchanged.
* Retain F. With opaque foreground the scroll run submitted 76,112
  terrain quads instead of 152,224. In a native optimized classification
  probe with 48, 256 and 2,048 distinct inputs, direct inspection cost
  about 10.3 ns per tile. A 2,048-slot table took 1.22, 1.48 and 3.45 ns
  respectively. Reject the 64-slot variant at 1.15, 5.58 and 5.61 ns.
  These are synthetic classification costs only.
* Retain G. Scroll content lookups fell from 78,518 to 4,606 after F
  (154,630 on dev). All remaining lookups hit in the warmed run. Native
  layer time versus F is inconclusive. Web layer time fell 30.3%.
  The two 2,048-entry scratch tables use stack space. Bank identity and
  the lifetime of the batch bound reuse. Dynamic content stays on the
  original path. Scroll peak surface bytes stayed at 8,790,276.
  This counter excludes stack and process memory.
* Defer I and J based on the component measurements after E and H.
  Defer K because scrolling reached about 60 Hz in the G series and
  other cases still cost more, including native resize and web partial
  visibility. A persistent cache would add invalidation paths. Defer L
  because the remaining snapshot cost does not justify changing rollback
  semantics with capacity p95 below 1 ms on both targets.
* To undo the series, revert commits individually in reverse order,
  starting with G `2709393`, F `ca6e62a`, the fixture `b827e92` before
  H `13f8296`, then E `20a7e19`, D `2605986`, C `981c830`, B `b5cb1aa`
  and A `e3ac21b`. Repeat the comparison after each rollback.

## Correctness and limits

On each backend both stable captures, dev and the final build matched
for 92,424 ordered main records, 219 edge records and 240 scheduled route
records. These include simulation, events, RNG and rendered output.
They are not all displayed frames. The renderer also compares cached and
forced redraw output within a build. Comparisons use the same backend.
This synthetic coverage does not establish parity for every possible
campaign or hardware configuration. The timed S4 reconnect uses state
restoration. Network integration runs separately. Only 60 Hz was available.
No raw traces, captures, extracted assets or game inputs are included here.

The separate native and Chromium device audits completed, including
eight atlas pages under eviction, eight zoom and fade recovery faults
and 126 forced index and color rebuilds per target. These functional
checks are independent of the alternating timing measurements.

The final Cargo suite with graphical and test-support enabled passed
882 library, 156 host, one check binary and five integration tests.
The host also spawned a filtered child test. Eighteen tests were marked
ignored by the project. The comparator unit tests passed. Formatting
checks passed for all changed Rust sources under src. Workspace-wide
formatting still differs in untouched cursor, combat and starport files.

## Alternating comparisons

Two five-run series per backend, final then dev, then dev then final. Each process warmed up separately. Times are microseconds. Tick rows are simulation only. Display rows cover the entire refresh including the wait for the next frame. The last two columns count intervals above 20 ms, 16 ms at fast speed or the nominal 60 Hz display interval.

| Target | Input | N per build | Dev mean | Final mean | Change | Dev p95 | Final p95 | Dev p99 | Final p99 | Late dev | Late final |
|---|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| native | S1idle | 2400 | 21.31 | 11.52 | -9.80 (-46.0%) | 26.9 | 16.0 | 68.9 | 23.1 | 0 | 0 |
| native | S1mid | 2400 | 99.69 | 55.90 | -43.79 (-43.9%) | 109.9 | 64.1 | 133.0 | 73.0 | 0 | 0 |
| native | S1cap | 2400 | 683.02 | 393.23 | -289.78 (-42.4%) | 728.1 | 423.0 | 764.1 | 751.0 | 0 | 0 |
| native | S2 | 2400 | 105.97 | 64.09 | -41.88 (-39.5%) | 161.9 | 102.0 | 192.2 | 150.9 | 0 | 0 |
| native | S3 | 900000 | 26.47 | 16.52 | -9.94 (-37.6%) | 31.0 | 21.0 | 38.1 | 26.0 | 0 | 0 |
| native | S4normal | 2400 | 40.64 | 29.24 | -11.40 (-28.1%) | 45.1 | 33.1 | 61.0 | 51.0 | 0 | 0 |
| native | S4fast | 2400 | 40.89 | 29.19 | -11.71 (-28.6%) | 46.0 | 33.1 | 62.0 | 46.0 | 0 | 0 |
| native | Idle | 360 | 16647.30 | 16643.69 | -3.60 (-0.0%) | 18534.9 | 17832.0 | 18826.0 | 18509.9 | 178 | 179 |
| native | Scroll | 360 | 16655.97 | 16647.42 | -8.55 (-0.1%) | 18522.0 | 17854.0 | 18690.8 | 18641.9 | 175 | 184 |
| native | Combat | 360 | 16642.00 | 16650.51 | +8.51 (+0.1%) | 18512.0 | 18180.1 | 18754.0 | 26812.1 | 181 | 172 |
| native | Hud | 360 | 16655.99 | 16658.69 | +2.70 (+0.0%) | 18575.0 | 18077.9 | 18757.1 | 19618.0 | 179 | 179 |
| native | Radar | 360 | 16655.97 | 16651.11 | -4.86 (-0.0%) | 18548.0 | 18074.0 | 18759.0 | 18615.0 | 172 | 186 |
| native | Fade | 360 | 16655.66 | 16655.03 | -0.63 (-0.0%) | 18537.0 | 18399.0 | 18725.2 | 18719.0 | 177 | 185 |
| native | Fit | 360 | 16652.21 | 16650.26 | -1.95 (-0.0%) | 18481.0 | 18281.9 | 18707.0 | 18664.1 | 173 | 175 |
| native | Resize | 360 | 16650.15 | 16652.20 | +2.05 (+0.0%) | 18489.1 | 18335.1 | 18775.0 | 18689.9 | 180 | 176 |
| native | Classic | 360 | 16647.67 | 16660.10 | +12.42 (+0.1%) | 18655.1 | 18219.9 | 18775.0 | 18636.9 | 169 | 169 |
| native | Hidden | 360 | 16645.08 | 16648.84 | +3.76 (+0.0%) | 18602.1 | 18348.0 | 18687.0 | 18708.0 | 184 | 180 |
| native | Partial | 360 | 16643.17 | 16650.86 | +7.70 (+0.0%) | 18631.0 | 18584.0 | 18827.9 | 18791.9 | 176 | 191 |
| native | Open | 360 | 16648.91 | 16643.77 | -5.13 (-0.0%) | 18566.8 | 18281.0 | 18763.8 | 18680.8 | 173 | 180 |
| web | S1idle | 2400 | 28.12 | 17.45 | -10.67 (-37.9%) | 40.0 | 25.0 | 45.0 | 35.0 | 0 | 0 |
| web | S1mid | 2400 | 135.26 | 78.23 | -57.03 (-42.2%) | 150.0 | 90.0 | 175.0 | 110.0 | 0 | 0 |
| web | S1cap | 2400 | 931.30 | 495.02 | -436.28 (-46.8%) | 995.0 | 540.0 | 1090.0 | 580.0 | 0 | 0 |
| web | S2 | 2400 | 139.16 | 81.01 | -58.15 (-41.8%) | 195.0 | 115.0 | 255.0 | 195.0 | 0 | 0 |
| web | S3 | 900000 | 33.46 | 19.89 | -13.58 (-40.6%) | 40.0 | 25.0 | 50.0 | 30.0 | 0 | 0 |
| web | S4normal | 2400 | 62.95 | 47.17 | -15.78 (-25.1%) | 75.0 | 55.0 | 100.0 | 80.0 | 0 | 0 |
| web | S4fast | 2400 | 61.83 | 45.55 | -16.27 (-26.3%) | 70.0 | 55.0 | 95.0 | 75.0 | 0 | 0 |
| web | Idle | 360 | 16651.72 | 16652.00 | +0.28 (+0.0%) | 16755.0 | 16755.0 | 17925.0 | 16790.0 | 162 | 172 |
| web | Scroll | 360 | 18465.46 | 17003.10 | -1462.36 (-7.9%) | 23345.0 | 19260.0 | 29530.0 | 21670.0 | 288 | 212 |
| web | Combat | 360 | 16658.39 | 17107.78 | +449.39 (+2.7%) | 18640.0 | 17135.0 | 21665.0 | 18715.0 | 152 | 164 |
| web | Hud | 360 | 16660.47 | 16655.15 | -5.32 (-0.0%) | 18160.0 | 16750.0 | 18580.0 | 16810.0 | 160 | 169 |
| web | Radar | 360 | 16658.82 | 16655.56 | -3.26 (-0.0%) | 17995.0 | 16755.0 | 18450.0 | 16805.0 | 156 | 179 |
| web | Fade | 360 | 16657.83 | 16766.82 | +108.99 (+0.7%) | 18120.0 | 18005.0 | 18570.0 | 18515.0 | 154 | 183 |
| web | Fit | 360 | 16651.62 | 16655.07 | +3.44 (+0.0%) | 18340.0 | 16740.0 | 18640.0 | 16770.0 | 158 | 170 |
| web | Resize | 360 | 16655.58 | 16655.29 | -0.29 (-0.0%) | 18185.0 | 16755.0 | 18585.0 | 16910.0 | 149 | 174 |
| web | Classic | 360 | 17980.68 | 18154.58 | +173.90 (+1.0%) | 21605.0 | 21740.0 | 22840.0 | 22895.0 | 250 | 235 |
| web | Hidden | 360 | 18936.65 | 18783.33 | -153.32 (-0.8%) | 23995.0 | 22705.0 | 27055.0 | 24540.0 | 292 | 239 |
| web | Partial | 360 | 19039.47 | 18359.69 | -679.78 (-3.6%) | 23760.0 | 22370.0 | 24940.0 | 23700.0 | 295 | 236 |
| web | Open | 360 | 19128.83 | 18943.72 | -185.11 (-1.0%) | 23555.0 | 22230.0 | 24460.0 | 30495.0 | 299 | 234 |

## Renderer experiments

Median of five mean elapsed times in milliseconds inside render_faded. These runs precede the alternating series above. Both changes are measured against their immediate predecessor and original dev. Counts are for one instrumented 36-frame run.

| Target | Input | Step | Layers ms | Δ prior | Δ dev | Terrain quads | Content lookups | Hits | Peak surface bytes | Hz |
|---|---|---|---:|---:|---:|---:|---:|---:|---:|---:|
| native | Idle | F | 0.002 | +0.000 (+0.0%) | -0.001 (-33.3%) | 0 | 69 | 69 | 8790276 | 60.06 |
| native | Scroll | F | 1.443 | -0.495 (-25.5%) | -0.620 (-30.1%) | 76112 | 78518 | 78518 | 8790276 | 60.08 |
| native | Combat | F | 0.790 | +0.032 (+4.2%) | -0.102 (-11.4%) | 0 | 16164 | 16164 | 8790276 | 60.09 |
| native | Hud | F | 0.020 | -0.002 (-9.1%) | -0.004 (-16.7%) | 0 | 2484 | 2484 | 8790276 | 60.04 |
| native | Radar | F | 0.023 | +0.002 (+9.5%) | +0.000 (+0.0%) | 0 | 2484 | 2484 | 8790276 | 60.06 |
| native | Fade | F | 0.393 | +0.063 (+19.1%) | -0.018 (-4.4%) | 0 | 69 | 69 | 8790276 | 60.07 |
| native | Fit | F | 0.003 | +0.001 (+50.0%) | +0.000 (+0.0%) | 0 | 70 | 70 | 8790276 | 60.05 |
| native | Resize | F | 2.046 | -0.199 (-8.9%) | -0.219 (-9.7%) | 63432 | 2520 | 2520 | 4077892 | 60.05 |
| native | Classic | F | 1.137 | -0.246 (-17.8%) | -0.343 (-23.2%) | 33942 | 36338 | 36338 | 8790276 | 60.04 |
| native | Hidden | F | 1.618 | -0.397 (-19.7%) | -0.392 (-19.5%) | 76112 | 78518 | 78518 | 8790276 | 60.07 |
| native | Partial | F | 1.600 | -0.493 (-23.6%) | -0.445 (-21.8%) | 76112 | 78518 | 78518 | 8790276 | 60.03 |
| native | Open | F | 1.548 | -0.395 (-20.3%) | -0.446 (-22.4%) | 76112 | 78518 | 78518 | 8790276 | 60.03 |
| native | Idle | G | 0.002 | +0.000 (+0.0%) | -0.001 (-33.3%) | 0 | 69 | 69 | 8790276 | 60.02 |
| native | Scroll | G | 1.454 | +0.011 (+0.8%) | -0.609 (-29.5%) | 76112 | 4606 | 4606 | 8790276 | 60.07 |
| native | Combat | G | 0.748 | -0.042 (-5.3%) | -0.144 (-16.1%) | 0 | 4484 | 4484 | 8790276 | 60.06 |
| native | Hud | G | 0.024 | +0.004 (+20.0%) | +0.000 (+0.0%) | 0 | 2484 | 2484 | 8790276 | 60.08 |
| native | Radar | G | 0.024 | +0.001 (+4.3%) | +0.001 (+4.3%) | 0 | 2484 | 2484 | 8790276 | 60.06 |
| native | Fade | G | 0.429 | +0.036 (+9.2%) | +0.018 (+4.4%) | 0 | 69 | 69 | 8790276 | 60.05 |
| native | Fit | G | 0.003 | +0.000 (+0.0%) | +0.000 (+0.0%) | 0 | 70 | 70 | 8790276 | 60.05 |
| native | Resize | G | 1.896 | -0.150 (-7.3%) | -0.369 (-16.3%) | 63432 | 2520 | 2520 | 4077892 | 60.05 |
| native | Classic | G | 1.184 | +0.047 (+4.1%) | -0.296 (-20.0%) | 33942 | 3716 | 3716 | 8790276 | 60.07 |
| native | Hidden | G | 1.384 | -0.234 (-14.5%) | -0.626 (-31.1%) | 76112 | 4606 | 4606 | 8790276 | 60.07 |
| native | Partial | G | 1.535 | -0.065 (-4.1%) | -0.510 (-24.9%) | 76112 | 4606 | 4606 | 8790276 | 60.04 |
| native | Open | G | 1.485 | -0.063 (-4.1%) | -0.509 (-25.5%) | 76112 | 4606 | 4606 | 8790276 | 60.06 |
| web | Idle | F | 0.002 | +0.000 (+0.0%) | -0.001 (-33.3%) | 0 | 69 | 69 | 8790276 | 60.04 |
| web | Scroll | F | 0.472 | -0.314 (-39.9%) | -1.092 (-69.8%) | 76112 | 78518 | 78518 | 8790276 | 56.32 |
| web | Combat | F | 0.098 | -0.047 (-32.4%) | -0.158 (-61.7%) | 0 | 16164 | 16164 | 8790276 | 60.04 |
| web | Hud | F | 0.012 | -0.001 (-7.7%) | -0.009 (-42.9%) | 0 | 2484 | 2484 | 8790276 | 60.04 |
| web | Radar | F | 0.012 | -0.001 (-7.7%) | -0.012 (-50.0%) | 0 | 2484 | 2484 | 8790276 | 60.04 |
| web | Fade | F | 0.079 | +0.005 (+6.8%) | -0.023 (-22.5%) | 0 | 69 | 69 | 8790276 | 58.29 |
| web | Fit | F | 0.002 | +0.000 (+0.0%) | +0.000 (+0.0%) | 0 | 70 | 70 | 8790276 | 60.05 |
| web | Resize | F | 0.308 | -0.319 (-50.9%) | -0.834 (-73.0%) | 63432 | 2520 | 2520 | 4077892 | 60.07 |
| web | Classic | F | 0.283 | -0.185 (-39.5%) | -0.578 (-67.1%) | 33942 | 36338 | 36338 | 8790276 | 50.83 |
| web | Hidden | F | 0.537 | -0.368 (-40.7%) | -1.253 (-70.0%) | 76112 | 78518 | 78518 | 8790276 | 49.57 |
| web | Partial | F | 0.539 | -0.362 (-40.2%) | -1.610 (-74.9%) | 76112 | 78518 | 78518 | 8790276 | 50.19 |
| web | Open | F | 0.542 | -0.360 (-39.9%) | -1.479 (-73.2%) | 76112 | 78518 | 78518 | 8790276 | 49.05 |
| web | Idle | G | 0.003 | +0.001 (+50.0%) | +0.000 (+0.0%) | 0 | 69 | 69 | 8790276 | 60.04 |
| web | Scroll | G | 0.329 | -0.143 (-30.3%) | -1.235 (-79.0%) | 76112 | 4606 | 4606 | 8790276 | 59.95 |
| web | Combat | G | 0.078 | -0.020 (-20.4%) | -0.178 (-69.5%) | 0 | 4484 | 4484 | 8790276 | 60.02 |
| web | Hud | G | 0.012 | +0.000 (+0.0%) | -0.009 (-42.9%) | 0 | 2484 | 2484 | 8790276 | 60.00 |
| web | Radar | G | 0.012 | +0.000 (+0.0%) | -0.012 (-50.0%) | 0 | 2484 | 2484 | 8790276 | 60.02 |
| web | Fade | G | 0.076 | -0.003 (-3.8%) | -0.026 (-25.5%) | 0 | 69 | 69 | 8790276 | 59.93 |
| web | Fit | G | 0.002 | +0.000 (+0.0%) | +0.000 (+0.0%) | 0 | 70 | 70 | 8790276 | 60.03 |
| web | Resize | G | 0.299 | -0.009 (-2.9%) | -0.843 (-73.8%) | 63432 | 2520 | 2520 | 4077892 | 60.08 |
| web | Classic | G | 0.220 | -0.063 (-22.3%) | -0.641 (-74.4%) | 33942 | 3716 | 3716 | 8790276 | 50.45 |
| web | Hidden | G | 0.388 | -0.149 (-27.7%) | -1.402 (-78.3%) | 76112 | 4606 | 4606 | 8790276 | 50.83 |
| web | Partial | G | 0.391 | -0.148 (-27.5%) | -1.758 (-81.8%) | 76112 | 4606 | 4606 | 8790276 | 48.71 |
| web | Open | G | 0.392 | -0.150 (-27.7%) | -1.629 (-80.6%) | 76112 | 4606 | 4606 | 8790276 | 49.71 |

## First G series and operation counts

Five warmed runs, in microseconds, before the alternating comparison.
Operation columns use the [baseline definitions](performance-baseline.md).
S3 rows with offsets cover 10,000 ticks per run. The first series includes
the isolated native deadline miss described above.

### native 2709393391

| Input | N | p50 | Mean range | p95 | p99 | Late | Median mean | Operations |
|---|---:|---:|---:|---:|---:|---:|---:|---|
| S1idle | 1200 | 11.0 | 11.2–11.7 | 16.0 | 21.9 | 0 | 11.47 | 1197 1864 49111 6967296 5 5 0 |
| S1mid | 1200 | 58.2 | 55.6–458.6 | 217.2 | 1035.9 | 1 | 96.18 | 5037 5704 211172 47600640 5 305 0 |
| S1cap | 1200 | 501.9 | 477.9–525.2 | 551.9 | 575.1 | 0 | 505.66 | 18480 19148 1294632 463228416 4 857 0 |
| S2 | 1200 | 76.1 | 80.9–82.2 | 124.0 | 176.9 | 0 | 81.48 | 4446 5160 218317 39903264 238 409 0 |
| S3 | 450000 | 18.1 | 18.5–19.2 | 24.1 | 27.9 | 0 | 19.00 | 539997 788534 20746092 3179355840 279 35 0 |
| S3-0 | 50000 | 16.9 | 16.6–18.4 | 23.1 | 26.0 | 0 | 17.11 | see S3 |
| S3-40000 | 50000 | 18.8 | 18.6–19.6 | 24.1 | 28.1 | 0 | 19.08 | see S3 |
| S3-80000 | 50000 | 18.8 | 18.9–19.3 | 24.1 | 28.1 | 0 | 19.03 | see S3 |
| S4normal | 1200 | 33.9 | 32.7–34.5 | 39.1 | 53.9 | 0 | 33.00 | 0 2520 59753 8373888 8 2 1 |
| S4fast | 1200 | 34.1 | 33.3–35.6 | 40.1 | 59.1 | 0 | 33.76 | 0 2520 59753 8373888 8 2 1 |
| Idle | 180 | 16659.5 | 16629.6–16670.1 | 17217.9 | 17711.2 | 84 | 16659.88 | 69 69 0 8790276 0 |
| Scroll | 180 | 16662.6 | 16637.5–16669.1 | 17568.1 | 17835.1 | 88 | 16646.54 | 4606 4606 76112 8790276 0 |
| Combat | 180 | 16661.5 | 16644.8–16668.5 | 17490.9 | 17700.0 | 85 | 16650.96 | 4484 4484 0 8790276 0 |
| Hud | 180 | 16671.9 | 16625.1–16655.1 | 17242.0 | 17727.1 | 93 | 16644.34 | 2484 2484 0 8790276 0 |
| Radar | 180 | 16671.5 | 16637.4–16664.0 | 17432.0 | 17803.0 | 91 | 16649.89 | 2484 2484 0 8790276 0 |
| Fade | 180 | 16656.9 | 16637.2–16663.6 | 17608.2 | 17722.8 | 83 | 16652.03 | 69 69 0 8790276 36 |
| Fit | 180 | 16664.0 | 16646.3–16661.0 | 17537.1 | 17859.9 | 88 | 16652.91 | 70 70 0 8790276 0 |
| Resize | 180 | 16658.0 | 16639.9–16656.0 | 17555.0 | 22173.2 | 84 | 16652.21 | 2520 2520 63432 4077892 0 |
| Classic | 180 | 16662.6 | 16625.1–16669.6 | 17309.0 | 17664.9 | 89 | 16646.22 | 3716 3716 33942 8790276 0 |
| Hidden | 180 | 16657.6 | 16633.8–16674.1 | 17560.0 | 20707.1 | 83 | 16647.37 | 4606 4606 76112 8790276 0 |
| Partial | 180 | 16669.5 | 16624.8–16672.8 | 17623.9 | 17732.1 | 93 | 16656.51 | 4606 4606 76112 8790276 0 |
| Open | 180 | 16663.4 | 16638.1–16664.2 | 17411.0 | 17715.9 | 89 | 16648.72 | 4606 4606 76112 8790276 0 |

### web 2709393391

| Input | N | p50 | Mean range | p95 | p99 | Late | Median mean | Operations |
|---|---:|---:|---:|---:|---:|---:|---:|---|
| S1idle | 1200 | 15.0 | 15.8–21.1 | 25.0 | 35.0 | 0 | 16.65 | 1197 1864 49111 3773952 5 5 0 |
| S1mid | 1200 | 75.0 | 74.9–76.7 | 90.0 | 100.0 | 0 | 75.44 | 5037 5704 211172 25783680 5 305 0 |
| S1cap | 1200 | 490.0 | 489.3–496.6 | 530.0 | 580.0 | 0 | 494.19 | 18480 19148 1294632 250915392 4 857 0 |
| S2 | 1200 | 75.0 | 79.6–82.6 | 115.0 | 195.0 | 0 | 81.08 | 4446 5160 218317 21614268 238 409 0 |
| S3 | 450000 | 20.0 | 19.8–19.9 | 25.0 | 30.0 | 0 | 19.84 | 539997 788534 20746092 1722151080 279 35 0 |
| S3-0 | 50000 | 20.0 | 18.7–19.0 | 25.0 | 30.0 | 0 | 18.81 | see S3 |
| S3-40000 | 50000 | 20.0 | 19.9–20.1 | 25.0 | 30.0 | 0 | 20.01 | see S3 |
| S3-80000 | 50000 | 20.0 | 19.7–19.8 | 25.0 | 30.0 | 0 | 19.75 | see S3 |
| S4normal | 1200 | 45.0 | 45.9–49.5 | 60.0 | 80.0 | 0 | 47.15 | 0 2520 59753 4535856 8 2 1 |
| S4fast | 1200 | 45.0 | 45.2–46.4 | 55.0 | 75.0 | 0 | 45.71 | 0 2520 59753 4535856 8 2 1 |
| Idle | 180 | 16655.0 | 16640.6–16660.0 | 17535.0 | 17645.0 | 84 | 16654.31 | 69 69 0 8790276 0 |
| Scroll | 180 | 17010.0 | 16649.7–17436.2 | 19000.0 | 20665.0 | 118 | 16681.39 | 4606 4606 76112 8790276 0 |
| Combat | 180 | 16640.0 | 16627.6–16678.1 | 17635.0 | 17735.0 | 83 | 16659.86 | 4484 4484 0 8790276 0 |
| Hud | 180 | 16655.0 | 16643.1–16676.2 | 17245.0 | 17520.0 | 69 | 16665.56 | 2484 2484 0 8790276 0 |
| Radar | 180 | 16647.5 | 16646.1–16670.4 | 17155.0 | 17645.0 | 73 | 16661.11 | 2484 2484 0 8790276 0 |
| Fade | 180 | 16640.0 | 16599.9–16788.3 | 17635.0 | 18080.0 | 85 | 16685.69 | 69 69 0 8790276 36 |
| Fit | 180 | 16667.5 | 16630.8–19435.7 | 17320.0 | 31710.0 | 90 | 16658.61 | 70 70 0 8790276 0 |
| Resize | 180 | 16650.0 | 16640.4–16667.9 | 17510.0 | 17675.0 | 83 | 16643.47 | 2520 2520 63432 4077892 0 |
| Classic | 180 | 20762.5 | 19286.8–24493.2 | 28665.0 | 31805.0 | 156 | 19823.19 | 3716 3716 33942 8790276 0 |
| Hidden | 180 | 20567.5 | 19452.1–19794.0 | 22250.0 | 25890.0 | 150 | 19672.36 | 4606 4606 76112 8790276 0 |
| Partial | 180 | 20687.5 | 19246.2–22415.8 | 23230.0 | 89265.0 | 152 | 20528.19 | 4606 4606 76112 8790276 0 |
| Open | 180 | 21127.5 | 19858.9–20631.9 | 23180.0 | 25125.0 | 152 | 20115.14 | 4606 4606 76112 8790276 0 |
