# Synthetic performance comparisons

Run from the repository root with the Chromium and loader setup in
[the render audit](../../docs/render-audit.md). No extracted pack is used.
Use a quiet machine and run the commands sequentially. The default comparison
candidate is committed HEAD. Commit the experiment before measuring it.

```sh
python3 -B -m unittest discover -s tools/performance
for target in native web; do
  python3 -B tools/performance/run.py "$target" trace HEAD
  python3 -B tools/performance/run.py "$target" edge HEAD
  python3 -B tools/performance/run.py "$target" count 96780d5
  python3 -B tools/performance/run.py "$target" time 96780d5
done
python3 -B tools/performance/report.py 96780d5
```

The trace driver queries GitHub's latest published release, rejects drafts
and prereleases, requires the corresponding local tag and checks the release
again after the series. The driver compares the release with itself before
testing original dev and the candidate on the same backend. Run the two
targets separately. A failed metadata query blocks acceptance. The time
and count modes work independently of GitHub.

All archives, local binaries and raw logs live in ignored
`target/performance/<commit>/<mode>`. The Cargo target directory is shared,
so run one build at a time. The injected observers use explicit attachment
points and fail when one changes. The gameplay sources come from each Git
archive, including its own lockfile. No historical campaign reference changes.

## Input version 1

* S1 uses the generated stage 5 Atreides scenario with seed [0,6,0], a
  stationary camera, 240 ticks, and 0, 16 or up to 256 additional requests
  for ground units in row order. Stop at actual category capacity.
* S2 adds eight units, sends them to one destination every 30 ticks, fires
  three simultaneous projectiles each time and interrupts every 50 ticks.
  Count admitted shots, movement and actor visits from the actual simulation.
* S3 runs the same stationary setup for 90,000 scheduler ticks with the
  match schedule to disable campaign endings. Retire and replace one actor
  every 300 ticks. Report 10,000-tick windows starting at offsets 0, 40,000
  and 80,000.
* S4 uses a generated three-seat authority on map 18 with seed [2,2,2].
  Run 240 ticks at both 20 and 16 ms. Move a scout at 41, reinstall a guest
  from a stream cut at 121 and forfeit seat 2 at 201. Check all seat digests,
  receipts and local cues in trace mode.
* The campaign observer drives 120 Classic and Extended observations,
  including the panel, save restoration and stage change. R1–R3 use 36
  frames per case. Scroll at 1, 8 and 32 pixels in both directions along
  the axes and diagonal with two corner jumps. Compare every composed
  image with a second composition and a forced redraw. Hidden, Partial
  and Open set the cell discovery flag to zero, checkerboard or full.

The main comparison checks 92,424 ordered records per capture. The separate
edge comparison adds 219 records. It removes the second FIELD actor’s VM,
retries without repairing it, restores the VM, and compares with uninterrupted
execution. Its terrain patterns include transparent tiles, holes in either
packed nibble, opaque tiles, flips and priority changes. Within a series
with unchanged observer code, compiler, device and release, pass
`--reuse-reference` to compare a new commit against both previous stable
captures and dev again without recompiling those three runs. Keep traces local.
Use only aggregate counts and timings in reports. The timed binary removes
the allocation delegate and world counters and skips trace serialization.
One untimed warm-up precedes five runs. For web timing the temporary loader
uses the monotonic browser clock in place of the millisecond wall clock.
Render intervals include waiting for presentation. GPU duration is unknown.

## Scheduled routes

`python3 -B tools/performance/run.py native route HEAD` runs a supplemental
S2 stream with eight units executing destination, route and delay callbacks.
Repeat with `web`. The default S2 sends direct route orders. This probe
distinguishes those calls from slot 12 inside a scheduler-owned transaction.
One warm-up and five 240-tick runs precede a separate exact replay.

## Retained scrolling

Run `python3 -B tools/performance/run.py native scroll HEAD`, then repeat
with `web`. Use the same reference reuse rules as trace. Scroll and Classic
use the R2 path including both corners. Open and Partial move continuously
by five horizontal and two vertical pixels, reversing horizontally after
18 observations. Partial also toggles one discovery flag every third frame.
A discovery flag alone need not change a rendered tile.

Each case warms up once, then logs five 36-frame series. The land column
in the log measures elapsed milliseconds inside terrain rendering per frame.
Run six checks each composition twice against a separate forced redraw
renderer so the candidate keeps its history across all 36 frames. Only
that final run reads pixels. Both compositions are also compared with
the released build and original dev (288 ordered records per backend).

Use mode `dirty` with the same commands to change four visible overlays,
including animated and marker tiles and a cycling shroud pattern, while
advancing visual clocks. The two corner jumps also move these edits out
of view. Compare each mode only against the matching reference input.
