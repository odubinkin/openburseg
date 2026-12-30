# Original dev measurements

The first series uses original dev `96780d5b304d4b15fc2874ea44e2acad72fc4324`
and GitHub stable `v0.5.0` at `4665c67359008080748938772810f8c95584ec60`.
Only measurements collected after unrelated development stopped are included.
Reproduce with [input version 1](../../tools/performance/README.md).
The report and harness share the same Git commit.

Rust 1.91.0 (f8297e351), locked Cargo release builds with graphical and
test-support, Darwin 27.3.0 arm64, Apple M1, low power mode off. Chromium
160.0.8195.19 ran WebGL through ANGLE Vulkan SwiftShader (software), 960×672,
scale 1. Native used the M1 device. The observed native display cadence
was 60 Hz. This setup does not select 50/120 Hz. The renderer uses nearest
sampling except for the resize filter exercise. GPU durations unavailable.

Five runs after warm-up. All times in microseconds. Percentiles pool all
samples. Range and median mean describe five independent run means.
Late counts exceed 20 ms (16 ms at fast speed) or the nominal 60 Hz
presentation interval, including scheduler jitter. A late interval need
not imply a lost frame. Native peak RSS was 140,263,424 bytes across the
whole timed process. Per-case RSS and browser process peaks are unavailable.
The renderer tracks device allocations independently.

For S1–S4 the operation columns give FIELD visits, world clones, allocation
requests, cloned script payload bytes, terrain detachments, empty contact
drains and sight copies per instrumented run. The host does not expose
FIELD visits to S4. Script sizes differ by target. Empty drains include
nested operations. Renderer columns give lookups, hits, terrain submissions,
peak target bytes and uploads. S1 ended with 6, 22 and 77 active actors
(79 historical at capacity). S2 admitted 24 shots and made 64 route calls
and 420 moves. S3 ended with seven active and 307 historical records.
S4 reports the complete authority step including projection.

### native 96780d5b30

| Input | N | p50 | Mean range | p95 | p99 | Late | Median mean | Operations |
|---|---:|---:|---:|---:|---:|---:|---:|---|
| S1idle | 1200 | 21.0 | 20.8–22.1 | 26.2 | 36.0 | 0 | 21.88 | 1197 3303 93579 12346272 5 245 0 |
| S1mid | 1200 | 123.0 | 115.6–130.3 | 138.0 | 161.9 | 0 | 121.41 | 5037 10983 431927 91654560 5 545 0 |
| S1cap | 1200 | 1615.0 | 1352.9–1660.1 | 1740.9 | 1818.9 | 0 | 1549.58 | 18480 37868 2670929 916102656 4 1097 0 |
| S2 | 1200 | 244.0 | 259.4–263.7 | 393.9 | 480.9 | 0 | 262.02 | 4446 10290 440563 79678944 238 649 0 |
| S3 | 450000 | 40.1 | 38.4–41.2 | 49.8 | 57.0 | 0 | 40.92 | 539997 1418533 40279733 5719501440 279 90035 0 |
| S3-0 | 50000 | 38.9 | 35.7–45.4 | 52.2 | 57.0 | 0 | 37.80 | see S3 |
| S3-40000 | 50000 | 38.9 | 38.7–40.9 | 48.9 | 56.0 | 0 | 39.98 | see S3 |
| S3-80000 | 50000 | 39.8 | 38.7–43.5 | 49.1 | 57.0 | 0 | 39.35 | see S3 |
| S4normal | 1200 | 67.0 | 64.5–86.0 | 78.9 | 135.9 | 0 | 65.03 | 0 4803 115032 15949440 8 242 4803 |
| S4fast | 1200 | 74.5 | 69.8–75.2 | 86.1 | 118.0 | 0 | 73.57 | 0 4803 115032 15949440 8 242 4803 |
| Idle | 180 | 16673.4 | 16577.6–16701.6 | 18579.0 | 18812.2 | 94 | 16646.88 | 69 69 0 8790276 0 |
| Scroll | 180 | 16645.0 | 16626.5–16655.3 | 18616.0 | 18772.8 | 80 | 16652.79 | 154630 154630 152224 8790276 0 |
| Combat | 180 | 16661.5 | 16458.1–16805.4 | 18586.2 | 19177.0 | 89 | 16670.08 | 28764 28764 10080 8790276 0 |
| Hud | 180 | 16657.0 | 16643.6–16654.4 | 18176.1 | 18698.0 | 82 | 16651.76 | 2484 2484 0 8790276 0 |
| Radar | 180 | 16654.5 | 16641.7–16686.2 | 18544.0 | 18790.0 | 84 | 16649.82 | 2484 2484 0 8790276 0 |
| Fade | 180 | 16669.5 | 16645.3–16672.6 | 18281.0 | 18589.0 | 93 | 16649.17 | 69 69 0 8790276 36 |
| Fit | 180 | 16680.5 | 16624.9–16676.5 | 18353.9 | 18827.9 | 95 | 16650.32 | 70 70 0 8790276 0 |
| Resize | 180 | 16665.9 | 16644.5–16654.7 | 17921.0 | 18492.0 | 89 | 16649.03 | 2520 2520 126864 4077892 0 |
| Classic | 180 | 16653.1 | 16633.1–16660.4 | 18055.9 | 18610.0 | 79 | 16649.16 | 70280 70280 67884 8790276 0 |
| Hidden | 180 | 16654.2 | 16591.5–16701.4 | 18533.0 | 18760.2 | 84 | 16641.91 | 154630 154630 152224 8790276 0 |
| Partial | 180 | 16657.6 | 16649.1–16700.9 | 18618.8 | 18889.0 | 85 | 16651.51 | 154630 154630 152224 8790276 0 |
| Open | 180 | 16664.0 | 16639.1–16658.6 | 18584.0 | 18765.9 | 89 | 16647.83 | 154630 154630 152224 8790276 0 |

### web 96780d5b30

| Input | N | p50 | Mean range | p95 | p99 | Late | Median mean | Operations |
|---|---:|---:|---:|---:|---:|---:|---:|---|
| S1idle | 1200 | 40.0 | 38.0–41.0 | 50.0 | 65.0 | 0 | 38.42 | 1197 3303 93579 6687564 5 245 0 |
| S1mid | 1200 | 200.0 | 196.1–214.7 | 230.0 | 250.0 | 0 | 199.08 | 5037 10983 431927 49646220 5 545 0 |
| S1cap | 1200 | 1180.0 | 1120.0–1195.3 | 1270.0 | 1360.0 | 0 | 1176.19 | 18480 37868 2670929 496222272 4 1097 0 |
| S2 | 1200 | 175.0 | 177.8–184.0 | 255.0 | 330.0 | 0 | 183.06 | 4446 10290 440563 43159428 238 649 0 |
| S3 | 450000 | 40.0 | 40.1–41.0 | 50.0 | 55.0 | 0 | 40.40 | 539997 1418533 40279733 3098063280 279 90035 0 |
| S3-0 | 50000 | 40.0 | 37.3–42.1 | 50.0 | 55.0 | 0 | 40.49 | see S3 |
| S3-40000 | 50000 | 40.0 | 38.9–40.9 | 50.0 | 55.0 | 0 | 40.24 | see S3 |
| S3-80000 | 50000 | 40.0 | 40.7–41.5 | 50.0 | 55.0 | 0 | 40.87 | see S3 |
| S4normal | 1200 | 85.0 | 84.7–89.2 | 100.0 | 135.0 | 0 | 85.77 | 0 4803 115032 8639280 8 242 4803 |
| S4fast | 1200 | 85.0 | 80.8–86.1 | 95.0 | 130.0 | 0 | 81.17 | 0 4803 115032 8639280 8 242 4803 |
| Idle | 180 | 19017.5 | 18484.3–20051.2 | 21695.0 | 22730.0 | 172 | 19050.83 | 69 69 0 8790276 0 |
| Scroll | 180 | 34065.0 | 31264.4–34872.5 | 39890.0 | 45010.0 | 179 | 32216.53 | 154630 154630 152224 8790276 0 |
| Combat | 180 | 24722.5 | 23410.6–24628.6 | 31520.0 | 37905.0 | 176 | 24158.89 | 28764 28764 10080 8790276 0 |
| Hud | 180 | 18765.0 | 18321.8–19779.6 | 21530.0 | 22485.0 | 171 | 19270.97 | 2484 2484 0 8790276 0 |
| Radar | 180 | 20907.5 | 19691.0–30848.2 | 28535.0 | 69555.0 | 178 | 20921.81 | 2484 2484 0 8790276 0 |
| Fade | 180 | 25970.0 | 25670.1–26375.6 | 27855.0 | 30215.0 | 180 | 25795.42 | 69 69 0 8790276 36 |
| Fit | 180 | 19895.0 | 18884.2–20517.8 | 22550.0 | 23615.0 | 180 | 20148.33 | 70 70 0 8790276 0 |
| Resize | 180 | 24815.0 | 24650.0–25118.8 | 28945.0 | 30315.0 | 180 | 24884.72 | 2520 2520 126864 4077892 0 |
| Classic | 180 | 36120.0 | 33030.6–35667.5 | 40740.0 | 41915.0 | 180 | 34892.36 | 70280 70280 67884 8790276 0 |
| Hidden | 180 | 37665.0 | 33976.5–36949.7 | 43615.0 | 48275.0 | 180 | 36466.53 | 154630 154630 152224 8790276 0 |
| Partial | 180 | 51892.5 | 38140.4–61823.6 | 93410.0 | 108290.0 | 180 | 54053.19 | 154630 154630 152224 8790276 0 |
| Open | 180 | 41442.5 | 38281.8–40584.0 | 45950.0 | 49750.0 | 180 | 38967.22 | 154630 154630 152224 8790276 0 |

## Median renderer CPU times in milliseconds and delivered refresh rate

| Backend | Scene | Prepare | Configure | Layers | Filter | Submit | Hz |
|---|---|---:|---:|---:|---:|---:|---:|
| native | Idle | 0.003 | 0.002 | 0.003 | 0.010 | 0.443 | 60.070 |
| native | Scroll | 0.088 | 0.003 | 2.063 | 0.006 | 0.828 | 60.050 |
| native | Combat | 0.278 | 0.002 | 0.892 | 0.008 | 1.018 | 59.990 |
| native | Hud | 0.095 | 0.002 | 0.024 | 0.010 | 0.466 | 60.050 |
| native | Radar | 0.095 | 0.002 | 0.023 | 0.010 | 0.436 | 60.060 |
| native | Fade | 0.003 | 0.002 | 0.411 | 0.006 | 0.767 | 60.060 |
| native | Fit | 0.003 | 0.002 | 0.003 | 0.009 | 0.471 | 60.060 |
| native | Resize | 0.003 | 0.449 | 2.265 | 0.367 | 0.372 | 60.060 |
| native | Classic | 0.085 | 0.003 | 1.480 | 0.007 | 0.649 | 60.060 |
| native | Hidden | 0.083 | 0.003 | 2.010 | 0.006 | 0.682 | 60.090 |
| native | Partial | 0.091 | 0.002 | 2.045 | 0.006 | 0.661 | 60.050 |
| native | Open | 0.086 | 0.002 | 1.994 | 0.006 | 0.684 | 60.070 |
| web | Idle | 0.004 | 0.002 | 0.003 | 0.014 | 0.145 | 52.490 |
| web | Scroll | 0.082 | 0.003 | 1.564 | 0.007 | 0.077 | 31.040 |
| web | Combat | 0.246 | 0.002 | 0.256 | 0.008 | 0.073 | 41.390 |
| web | Hud | 0.078 | 0.002 | 0.021 | 0.013 | 0.107 | 51.890 |
| web | Radar | 0.085 | 0.002 | 0.024 | 0.015 | 0.125 | 47.800 |
| web | Fade | 0.004 | 0.002 | 0.102 | 0.007 | 0.067 | 38.770 |
| web | Fit | 0.004 | 0.002 | 0.002 | 0.014 | 0.114 | 49.630 |
| web | Resize | 0.004 | 0.100 | 1.142 | 0.035 | 0.054 | 40.190 |
| web | Classic | 0.081 | 0.003 | 0.861 | 0.007 | 0.077 | 28.660 |
| web | Hidden | 0.083 | 0.003 | 1.790 | 0.007 | 0.076 | 27.420 |
| web | Partial | 0.105 | 0.004 | 2.149 | 0.010 | 0.096 | 18.500 |
| web | Open | 0.093 | 0.004 | 2.021 | 0.008 | 0.085 | 25.660 |

## Release comparison

Both captures of stable and the original dev capture passed independently
on native and WebGL. Each capture contained 92,424 main records and 219
edge records. The two blocked UNIT attempts had identical serialized state.
The repaired pass matched the uninterrupted pass. The main campaign and
mixed-ink probes had no mismatched presentations. The comparator rejected
missing, extra, reordered, empty, single-pixel and transient RNG fixtures.

The largest measured tick cost is the saturated FIELD workload. Test A
first. The clone counts include all nested work. S2 is a group-route and
projectile workload, so use the focused harvester and death tests alongside
it. S4 exercises replication via a new stream cut, without socket latency.
These numbers do not establish standalone projection costs or GPU time.
