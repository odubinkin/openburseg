# Simulation experiments

Same inputs, compiler, devices and release as [the baseline](performance-baseline.md).
Use [the comparison driver](../../tools/performance/README.md) with the
commit shown in each row. Units are microseconds. Mean is the median
of five warmed run means, range is the minimum and maximum. Each step
passed both native and web comparisons against v0.5.0
(`4665c67359008080748938772810f8c95584ec60`), 92,643 ordered observations
on each target. C also exercised 240 scheduled UNIT ticks per target.
For C the table gives median statistics over five series with reversed
and forward build order. Other steps show the initial series. Negative
changes mean lower time. The S2 supplement measures slot 12 separately.

| Step | Backend | Work | Mean | Range | p95 | p99 | Δ dev | Δ prior |
|---|---|---|---:|---:|---:|---:|---:|---:|
| A e3ac21b | native | S1idle | 16.10 | 16.03–16.31 | 21.0 | 29.8 | -5.78 (-26.4%) | -5.78 (-26.4%) |
| A e3ac21b | native | S1mid | 79.53 | 75.23–80.13 | 89.2 | 97.0 | -41.88 (-34.5%) | -41.88 (-34.5%) |
| A e3ac21b | native | S1cap | 767.73 | 690.78–934.11 | 984.9 | 1052.1 | -781.85 (-50.5%) | -781.85 (-50.5%) |
| A e3ac21b | native | S2 | 150.97 | 149.85–184.07 | 283.0 | 352.1 | -111.05 (-42.4%) | -111.05 (-42.4%) |
| A e3ac21b | native | S3 | 27.09 | 26.40–27.55 | 33.9 | 41.0 | -13.83 (-33.8%) | -13.83 (-33.8%) |
| A e3ac21b | web | S1idle | 24.79 | 24.35–28.90 | 35.0 | 45.0 | -13.62 (-35.5%) | -13.62 (-35.5%) |
| A e3ac21b | web | S1mid | 106.52 | 106.15–110.71 | 125.0 | 135.0 | -92.56 (-46.5%) | -92.56 (-46.5%) |
| A e3ac21b | web | S1cap | 619.12 | 580.02–663.04 | 685.0 | 720.0 | -557.06 (-47.4%) | -557.06 (-47.4%) |
| A e3ac21b | web | S2 | 110.40 | 107.67–111.27 | 175.0 | 235.0 | -72.67 (-39.7%) | -72.67 (-39.7%) |
| A e3ac21b | web | S3 | 26.56 | 26.25–26.67 | 35.0 | 40.0 | -13.84 (-34.3%) | -13.84 (-34.3%) |
| B b5cb1aa | native | S2 | 123.15 | 122.48–123.32 | 186.9 | 264.2 | -138.87 (-53.0%) | -27.82 (-18.4%) |
| B b5cb1aa | web | S2 | 98.98 | 97.40–104.27 | 140.0 | 225.0 | -84.08 (-45.9%) | -11.42 (-10.3%) |
| C 981c830 | native | route | 94.93 | 93.94–95.00 | 129.9 | 143.1 | -48.38 (-33.8%) | -3.75 (-3.8%) |
| C 981c830 | web | route | 138.06 | 132.19–155.60 | 195.0 | 230.0 | -83.46 (-37.7%) | -6.54 (-4.5%) |
| D 2605986 | native | S4normal | 37.38 | 37.04–38.01 | 42.9 | 59.1 | -27.65 (-42.5%) | +0.18 (+0.5%) |
| D 2605986 | native | S4fast | 37.32 | 37.09–37.96 | 42.9 | 59.1 | -36.26 (-49.3%) | -0.06 (-0.2%) |
| D 2605986 | web | S4normal | 49.06 | 48.42–51.04 | 60.0 | 85.0 | -36.71 (-42.8%) | -0.92 (-1.8%) |
| D 2605986 | web | S4fast | 48.73 | 47.60–51.02 | 60.0 | 80.0 | -32.44 (-40.0%) | -0.50 (-1.0%) |
| E 20a7e19 | native | S1idle | 12.34 | 12.17–12.59 | 16.9 | 24.1 | -9.54 (-43.6%) | -1.22 (-9.0%) |
| E 20a7e19 | native | S1mid | 59.84 | 58.52–60.01 | 68.2 | 78.0 | -61.56 (-50.7%) | -1.26 (-2.1%) |
| E 20a7e19 | native | S1cap | 620.11 | 606.61–707.79 | 744.1 | 1821.0 | -929.47 (-60.0%) | +56.50 (+10.0%) |
| E 20a7e19 | native | S2 | 104.83 | 103.90–105.34 | 155.9 | 225.1 | -157.19 (-60.0%) | +9.42 (+9.9%) |
| E 20a7e19 | native | S3 | 21.93 | 21.27–22.45 | 28.1 | 34.1 | -18.99 (-46.4%) | -0.01 (-0.1%) |
| E 20a7e19 | web | S1idle | 21.23 | 20.50–24.69 | 30.0 | 40.0 | -17.19 (-44.7%) | -0.54 (-2.5%) |
| E 20a7e19 | web | S1mid | 98.00 | 97.35–98.44 | 115.0 | 125.0 | -101.08 (-50.8%) | +9.12 (+10.3%) |
| E 20a7e19 | web | S1cap | 589.48 | 579.81–624.06 | 655.0 | 680.0 | -586.71 (-49.9%) | +4.73 (+0.8%) |
| E 20a7e19 | web | S2 | 108.40 | 103.19–115.38 | 155.0 | 265.0 | -74.67 (-40.8%) | +16.94 (+18.5%) |
| E 20a7e19 | web | S3 | 22.00 | 21.66–22.45 | 30.0 | 35.0 | -18.40 (-45.5%) | -1.32 (-5.7%) |

## Decisions

* A saved exactly 1,197, 5,037 and 18,480 snapshots at the three S1 loads,
  4,446 in S2 and 539,997 in S3. Standalone rollback still ends before UNIT.
* B removed another 444 world copies in S2. Both builds reported 64 route
  requests, 420 moves and 24 launched projectiles. Motion and reload ordering
  are covered by the targeted movement and projectile suites.
* C saved one copy per scheduled route. Median series p95 fell from 163
  to 130 on native and 260 to 195 on web. The native mean is noisy.
  A public callback can still resume a pending script.
* D reduced copies of the 4,096-byte mask from 2,760 after B to one
  detachment in each S4 case. Allocations fell from 70,112 to 67,352.
  Accept for the memory traffic improvement. Latency is inconclusive.
* E avoided 240 empty drains in S2 and 90,000 in S3. The initial S2
  slowdown triggered two additional series in E/D then D/E order.
  Native S2 means for E versus D were 66.23 vs 70.23 and 71.19 vs 70.13.
  Web means were 85.62 vs 87.28 and 94.35 vs 87.98. No consistent tail
  regression reproduced. Native S3 means were 17.63 vs 19.12 and 17.93
  vs 19.05. Web S3 means were 21.43 vs 23.36 and 21.73 vs 23.37.
  Retain for lower snapshot counts and repeatable S3 improvement.

## Storage review after E

Run `python3 -B tools/performance/run.py native components 20a7e19`
and repeat with web. Each value is the median of five 2,000-operation
batches after warm-up. All columns except setup count are microseconds.
The expanded mission duplicates only the synthetic setup for a copy-cost
sensitivity test. It never admits excess actors into a running world.

| Backend | Work | Setup | World | Mission | 16× setup | Scripts | Map | Map and write |
|---|---|---:|---:|---:|---:|---:|---:|---:|
| native | S1idle | 18.000 | 1.082 | 0.138 | 0.876 | 0.154 | 0.146 | 4.122 |
| native | S1mid | 18.000 | 1.534 | 0.135 | 0.867 | 0.304 | 0.354 | 4.633 |
| native | S1cap | 18.000 | 3.753 | 0.153 | 0.962 | 1.104 | 1.079 | 5.874 |
| native | S2 | 18.000 | 1.714 | 0.152 | 0.983 | 0.319 | 0.404 | 4.418 |
| native | S3 | 18.000 | 1.280 | 0.153 | 0.987 | 0.180 | 0.170 | 4.130 |
| web | S1idle | 18.000 | 1.820 | 0.212 | 2.160 | 0.268 | 0.150 | 2.585 |
| web | S1mid | 18.000 | 2.723 | 0.230 | 2.355 | 0.585 | 0.482 | 3.210 |
| web | S1cap | 18.000 | 5.032 | 0.220 | 2.183 | 1.700 | 1.450 | 4.175 |
| web | S2 | 18.000 | 2.850 | 0.228 | 2.375 | 0.598 | 0.512 | 3.217 |
| web | S3 | 18.000 | 1.817 | 0.212 | 2.183 | 0.270 | 0.155 | 2.495 |

H merits an isolated experiment. The cost of duplicating setup and labels
grows with mission size and is paid even when the snapshot never writes
mission state. Test shared ownership of the definition with copy-on-write
for mutable conditions, retaining the existing wire order. Check legacy
saves, independent mutations and unchanged serialized ticks.

Defer I. Script cloning is about 29% of a saturated native snapshot and
34% on web, less at lower loads. It does not dominate snapshots. Paging
would need new iteration, removal, re-entry and save behavior for public
maps. Defer J. S2 has 238 detachments per 240 ticks. The incremental
first-write cost is about 4 microseconds native and 2.7 web. S3 has just
279 detachments in 90,000 ticks. This does not justify changing every cell
lookup or the save representation. Revisit only if profiles change.
