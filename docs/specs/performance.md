# Performance improvement plan

This proposal covers the simulation, multiplayer and battlefield renderer on native and WebAssembly builds. No speedup is assumed. Prioritize the smallest change that measurably improves a representative workload while preserving the released game.

## 0. Establish the baseline before optimizing

**Do not change production behavior or begin optimization until the baseline report and reproducible comparisons are ready.** Complete this phase in a separate measurement task. Keep all instrumentation identical between builds and independently switchable.

### Choose the references

| Purpose | Reference | How to use it |
| --- | --- | --- |
| Performance | Unoptimized local `dev` at the creation of `performance` | Preserve this tree for the entire series. The merge base at branch creation was `96780d5b304d4b15fc2874ea44e2acad72fc4324`. Measure every candidate against it and the previous accepted step. |
| Gameplay and rendered frames | **Latest published stable OpenBurseg release** | Resolve the current release at the start of each comparison series and recheck before acceptance. Build from the corresponding release tag. Never hard-code a historical commit as the release selector. |

Use the project's published release metadata, excluding drafts and prereleases. Verify the matching local tag with `git rev-parse --verify "refs/tags/$RELEASE^{commit}"`. Record the resolved version and commit in each report so both sides of a run remain reproducible. A branch tip or the greatest locally available tag alone cannot establish publication. If current release metadata is unavailable, collect timings but leave the release gate pending. If a new stable release appears, repeat the reference checks against it before acceptance.

First compare unoptimized dev with the release on the workloads below. Investigate any pre-existing mismatch before touching the affected path. Do not bless a difference by regenerating expected output from the candidate. If the release changes during the project, retain the original performance baseline and repeat the dev versus release comparison.

The [campaign parity runner](../../tools/campaign_parity/run.py) has a historical constant named `MAIN`. Its `--network-reference` option selects the candidate. Leave the existing historical regression suite intact. Add a separate release comparison mode or driver during measurement work. It must run the same observers on the resolved release, unoptimized dev and candidate. A pass against the historical constant cannot satisfy release parity.

### Fixtures and repository boundaries

- Follow the [resource policy](../../LEGAL.md). All default tests, benchmarks and CI runs must work without a ROM or extracted pack. Build on [synthetic fixtures](../../src/test_fixtures.rs) using invented maps, scripts, commands, sprites, palettes and tile patterns. Generate boundary cases from documented dimensions and rules. Use deterministic seeds and versioned input generators.
- Never commit ROM fragments or extracted resources, including copied constants, palettes, tables, scripts, re-encodings, embedded binaries or fixtures reconstructed from game data. This includes test expectations, benchmark outputs, documentation and task artifacts.
- Use user-supplied local assets only for supplementary checks that synthetic fixtures cannot cover. Keep captures, memory dumps, audio, saves and raw traces in memory or ignored temporary storage under `target/`. Delete temporary outputs after diagnosis. Do not upload them as CI artifacts. Store only reviewed aggregate measurements, counts, configuration and reproduction instructions in Git. Inspect staged paths and content before every commit.

### Workload matrix

Use pre-generated input streams and a fixed logical clock. Record the seed, map, actors actually admitted, tick count, input sequence version and camera path. Use valid capacities and report saturation. Run the same inputs on both sides.

| ID | Synthetic experiment | Primary measurements |
| --- | --- | --- |
| S1 | Idle base, then increasing active rosters up to capacity. Hold the camera still. Exercise idle scripts, delayed callbacks and active units separately. | Time per FIELD pass, world clones per actor, allocations and script bytes copied |
| S2 | Group moves through a narrow passage, blocked routes, harvesters returning, moving targets, simultaneous projectiles, impacts and deaths | Tick p95/p99, route calls, moves, projectiles, terrain copies and blocked retries |
| S3 | 90,000 ticks of spawn, retire and replace activity. Compare equal early, middle and late windows at similar live counts. | Wall time, peak memory, live versus historical records, actor cost by window |
| S4 | Multiplayer with two or more seats, stationary and exploring scouts, overlapping sight, elimination and reconnect. Replay identical orders at both supported speeds. | Host tick and projection time, allocations, sight copies, per-seat output |
| R1 | Classic and Extended at fixed sizes. Idle, credits only, radar, palette fade, dense combat, cursor and HUD changes | CPU preparation and submission, frame intervals, uploads, quads and layer rebuilds |
| R2 | Horizontal, vertical and diagonal scrolling at 1, 8 and 32 source pixels, map edges, reversal, zoom out to fit, resize and camera jumps | Captured and submitted tiles, atlas lookups, surface allocations, missed refreshes |
| R3 | Fully hidden, partially revealed and open terrain. Mix transparent, opaque, flipped and animated tiles and overlapping sprites. | Eliminated layers, atlas hits, CPU cost, identical final pixels |

Start with the [render audit](../render-audit.md) and [network testing guide](../network-testing.md). Run the existing synthetic checks below, then add the missing simulation workloads, counters and release driver. The commands alone do not implement the full matrix.

```sh
cargo test --locked -p openburseg --features graphical,test-support
cargo run --locked --release --features graphical,test-support --example render_audit -- --profile-workloads
cargo build --locked --release --features graphical,test-support --example render_audit --target wasm32-unknown-unknown
```

Follow the render audit's browser loader and Chromium instructions. Record browser version, hardware acceleration, GPU backend, drawable size, device scale, filters and effective refresh rate. Keep native and browser results separate. Use identical locked release builds within each timing comparison. Record compiler, flags, OS, CPU, GPU, power mode and harness revision.

### Measurement and decision rules

1. Warm each workload until caches and browser compilation stabilize. Run at least five measured repetitions per build and target. Establish baseline noise with repeated unchanged runs. Alternate baseline and candidate order when comparing. Exclude loading and shader warm-up from steady-state measurements and report startup separately.
2. Measure headless simulation independently from rendering. For interactive runs request 50, 60 and 120 Hz where available and record actual delivery. Report tick deadlines at 20 and 16 ms by speed and frame deadlines at the measured display interval. CPU submission time cannot establish GPU duration. Mark unavailable GPU measurements explicitly.
3. Keep frame capture, allocation tracing and clone counters out of timed runs. Use separate instrumented runs with the same inputs. Reuse the [world clone counter example](../../src/world/scheduler/gameplay_tests/construction.rs). Count copy-on-write detachments separately from cheap shared handle clones.
4. Publish a reviewed baseline table before optimization. Each row must include build, workload, target, repetitions, sample count, median, run range, p95, p99, deadline misses, peak memory and relevant operation counts. Record exact commands and environment alongside it. Preserve raw timing distributions locally. Historical [measurements](refactoring-02.md) only guide workload selection.
5. For each change report absolute and percentage differences versus both original dev and the previous accepted build. Treat improvements within normal run variation as inconclusive. Repeat noisy comparisons. Reject reproducible regressions in tail latency, memory or unrelated workloads unless separately reviewed. Keep a change only with a measurable benefit on its target workload and passing correctness checks.

## 1. Mandatory frame-by-frame verification

**Every risky change must pass a complete frame-by-frame comparison with the latest stable release before acceptance.** Apply this to all transaction, RNG, movement, visibility, script, storage and rendering changes below, including small edits. Repeat for the combined branch. A final state checksum, sampled screenshots or a visually clean playthrough cannot replace this gate.

1. Replay the same synthetic inputs, RNG initialization, tick deadlines, presentation requests, camera, viewport, settings and input timing on each build. Use identical backends and device settings within each pair. Include frames with zero or multiple simulation ticks, interruptions, pause, save/restore and retries. Separate deterministic replay from real-time performance testing.
2. At every logical tick compare canonical gameplay state, RNG consumption and state, execution order, pending work, script state, events, audio cues and per-seat disclosures. On blocked operations compare the committed actor boundary and the next retry. Compare logical values independently of addresses, page layout and private caches.
3. At every requested presentation compare frame number, associated tick, publication and final RGBA pixels including terrain, sprites, HUD, radar, cursor, fades and overlays. Include repeated frames. Compare native to native and browser to browser. Compare buffers directly or use lossless per-frame digests with a pixel diff on failure. Missing, extra, reordered or mismatched frames fail the run.
4. Prove the harness detects a one-frame pixel change, a missing repeated frame and a transient RNG divergence that later reconverges. Require nonempty traces and exact expected counts. Exercise the release against itself twice before evaluating dev.
5. On the first divergence stop acceptance. Report workload, seed, target, frame, tick, actor, differing field or pixel coordinates and reproduction command. Keep diagnostic images and raw data local. Fix or revert the isolated change and rerun the full affected matrix. No tolerance based on average image quality or timing is allowed.

## 2. Small, independently measurable changes

Start with A. Re-rank the rest using phase 0. Use one reviewable change per experiment. Preserve public entry points and standalone error semantics.

### A. Remove the duplicate FIELD snapshot

The [scheduler](../../src/world/scheduler/frame.rs) already wraps each admitted actor in a world and RNG transaction. [FIELD](../../src/world/live.rs) takes another snapshot for its prefix. Extract a shared prefix and a scheduler-only entry that relies on the outer rollback. Keep the standalone wrapper's original rollback boundary before scripts and the tail. Preserve pending scripts, queued orders and input interruption points.

**Check S1–S3.** Expect one fewer world clone per eligible actor visit. Test skipped frigates, cargo, retirement during movement, prefix failure, script failure and retries. Compare clone counts with identical nested work.

### B. Reuse the transaction for movement and projectiles

Route only already-protected [movement](../../src/world/live/motion.rs) through `commit_movement_inner`. Factor [projectile work](../../src/world/combat/projectile.rs) so the protected path includes the same reload update exactly once. Preserve residual speed phase, nested damage and object release order. Keep independent rollback wherever a caller can recover from an error and continue.

**Check S2.** Count snapshots separately for moves and projectile ticks. Exercise turning without movement, failed entry, crushing, impact, removal and a late failure after RNG draws.

### C. Avoid nested route snapshots

Trace [UNIT callbacks](../../src/world/host/callbacks.rs) to [route_unit](../../src/world/live.rs). Use an internal route entry only when every failure propagates to the enclosing rollback. Keep the public wrapper for standalone or recoverable calls. Preserve route tie breaking, reservations and RNG order.

**Check S2.** Compare route sequences, blocked paths, no target, repeated orders and failed retries. Measure clones per route and group-order tick latency.

### D. Share multiplayer exploration data

Replace the independently cloned 4,096-byte [sight mask](../../src/world/skirmish.rs) with shared storage. In [reveal_for_house](../../src/world/visibility.rs) check whether a bit is new before requesting writable access. Avoid replacing identical masks in `refresh_sight`. Preserve historical discovery after death or movement.

**Check S4.** Expect zero sight detachments on unchanged exploration. Verify overlapping sight, independent snapshots, feedback recipients and absence of hidden enemy information for every seat.

### E. Skip empty contact transactions

Expose a read-only pending-contact check on [WorldMap](../../src/world/map.rs). Skip only the empty drain transaction in FIELD return. Retain the input poll, phase transition, ordered nonempty drain and its independent retry boundary.

**Check S1 and S2.** Count skipped transactions. Compare empty, repeated and mixed contacts, an interrupted pass and a failing final drain.

### F. Cull fully occluded terrain

In [terrain layer selection](../../src/bin/host/renderer/land.rs) resolve priority first. If every pixel of the winning foreground has nonzero ink, submit only that tile with its original attributes. Classify both nibbles of packed bytes. Compare cached classification cost with direct inspection. Preserve blank and partial overlays.

**Check R1–R3.** Cover both priority orders, ties, holes, flips and sprite priority. Measure saved submissions against classification cost. Require pixel equality against the release and full redraw.

### G. Reduce repeated atlas lookups

Profile the [content-keyed atlas](../../src/bin/host/renderer/device.rs) first. Trial a bounded direct lookup for immutable terrain tiles. Include source bank and asset generation, preserve per-use attributes and invalidate stale slots on eviction or reload. Keep dynamic images on the existing path. Avoid pinning unused pages through cached handles.

**Check R2 and R3.** Measure content lookups, hit rate and memory. Force eviction, animated bank changes, marker updates, asset replacement and device recovery.

## 3. Larger changes, conditional on evidence

Proceed only if measurements after the small changes still identify the relevant cost. Give each item its own design review and rollback commit. Run the full frame gate for each.

| Candidate | Implementation and decision criterion | Required stress checks |
| --- | --- | --- |
| H · Medium · Immutable mission data | Measure allocations from [mission setup and labels](../../src/mission.rs). Share immutable fields across worlds while retaining independent mutable conditions. Keep public access and save compatibility. Proceed if mission size materially affects snapshot cost. | S1/S3 with small and large setups, mission transitions, old saves and failed transactions |
| I · Large · Script storage | If [script contexts](../../src/world/scripts.rs) dominate clone cost, prototype independently shared pages following [actor records](../../src/world/actor_records.rs). A shared whole map can still detach on every script removal. Preserve ID ordering and callback reinsertion. | S1–S3 at increasing counts, re-entry, deactivation, ID reuse, delayed VM state, blocked callbacks and save round trips |
| J · Large · Terrain storage | Measure first writes to shared cells. Compare 8×8 and 16×16 pages against the current shared vector, including lookup overhead. Keep restoration data independent and stable row-major serialization. Consider splitting occupancy only if paging is insufficient. | S2/S3, page edges, shared cells, shroud, explosions, construction and failed writes across pages |
| K · Large · Incremental scrolling | If scrolling still dominates R2, retain overlapping terrain in blocks or a ring buffer. Rebuild exposed strips and dirty cells. Fall back to full preparation on discontinuities, generation changes and uncertain invalidation. | R1–R3, sub-tile pans, diagonal reversals, markers, fog, animated banks, resize, zoom, resource loss and full redraw comparison |
| L · Very large · Undo journal | Last resort if remaining world snapshots dominate after A–J. Prototype one bounded operation behind a switch. Record first writes, nested checkpoints, RNG, queues, indexes and side effects. Retain the clone-based reference until rollback is proven. | All workloads, injected failure at each mutation boundary, nested recoverable errors, interrupted passes, save/restore and multiplayer replay |

## 4. Delivery order and completion

- **Measurement milestone** — deliver synthetic workloads, reference resolution, verified comparison harness, noise ranges and the original dev report. Block optimization until complete.
- **Simulation milestone** — evaluate A, then B and C separately. Evaluate D and E independently. Re-profile before selecting H, I or J.
- **Rendering milestone** — evaluate F and G separately. Attempt K only if measured scroll cost justifies the added invalidation logic. Review L separately after all cheaper options.
- **Final review** — repeat the entire matrix against original dev and the latest stable release for their respective purposes. List accepted, rejected and inconclusive experiments with measurements, parity counts, remaining risks and revert commits. Confirm the staged diff contains no protected inputs or outputs. Leave game speed, deterministic order, balance and visual quality unchanged.
