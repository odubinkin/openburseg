# Refactoring 02 — Rust arithmetic, mission state and data-free builds

**Reviewed against `ad8c2ad`.** This is an implementation plan. The measurement results describe the current engine and isolated alternatives. The changes below still require implementation.

| Priority | First deliverable | Acceptance |
| --- | --- | --- |
| P0 | Remove data-shaped fixtures, separate local packs from distributable files and establish a replay baseline. | Clean public builds, local provenance review and a comparison that detects an injected regression. |
| P1 | Change only the bearing search to `partition_point`. Keep externally loaded sine and cosine, existing displacement and production rounding. Remove redundant world copies before changing storage. | Exact gameplay agreement with the same stream. Measure each optimization independently. |
| P2 | Bound the two searches that wait for repeated RNG state, then migrate the byte generator. Preserve `GameRandom::range`. | Guaranteed search termination, unchanged byte mapping and reproducible runs with the new stream. |
| P3 | Investigate the remaining startup and audio costs when profiles justify it. | Demonstrable improvement on the affected target. |

The [RNG exit conditions](#rng-exit-conditions) are prerequisites for switching generators. The [delivery sequence](#delivery-and-rollback) separates intentional behavior changes from exact optimizations.

## What has changed since the first review

[Refactoring 01](refactoring-01.md) describes an older engine. The two rows below come from the [saved comparison](../../.agentplane/tasks/202612160606-EQAR93/performance-report.md) ending at `5749370`. The engine was unchanged through the measurement revision `17c8eb4`. The only subsequent change under `src` through `ad8c2ad` was [range documentation](../../src/world/scripts.rs#L511). Separate measurements below isolate cloning and geometry on one Apple M1. They do not establish frame or mission speedups.

| Evidence from the report | What to investigate next |
| --- | --- |
| At 90,000 ticks with churn, native wall time fell from 40.20 to 2.13 s and web from 47.23 to 8.38 s. Within the newer build, actor p95 rose from 18.50 to 42.75 µs on native and from 25 to 50 µs on web between early and late windows. | [Team execution](../../src/world/scheduler/frame.rs#L186) already uses the caller's transaction and [actor records](../../src/world/actor_records.rs#L14) share pages. Separate history-dependent costs from the fixed cost of cloning the map. |
| At 60 requested frames/s, web CPU p99 fell from 3.25 to 2.50 ms while frame interval p99 rose from 23.08 to 28.05 ms. Uploads at 50 requests/s increased from 666 to 758 on both targets. | Log why a frame was redrawn and when the browser delivered it. The data cannot assign the longer gaps to Rust, audio or the browser. Native at 120 requested delivered about 60, so obtain a real high-refresh run before drawing conclusions. |

Keep the existing [texture reuse](../../src/bin/host/gameplay.rs#L614), [borrowed resource reads](../../src/assets.rs#L142), [bounded clock backlog](../../src/bin/frame_clock/mod.rs#L4) and [worklet queue](../../web/audio.js#L27). The old sprite output and descriptor caps have already been removed. Treat the remaining limits individually.

## P0 · Keep game data outside the application and tests

The [repository boundary](../../LEGAL.md) applies to source, comments, generated code, test expectations, snapshots, browser files and distributed binaries. No ROM fragments or extracted content may be embedded, including reordered or re-encoded tables, translated text, graphics, scripts, audio or recorded output. The extractor alone takes a user-supplied cartridge as input. The engine may consume a separate user-supplied pack at runtime. Public builds and tests must work without either input.

### Findings and first changes

1. **Replace matching test literals.** A read-only check confirmed the local ROM digest against the README and verified sizes and hashes of 1,614 local manifest entries. The source scan covered 335 tracked paths under `src`, `tests`, `extractor`, `tools` and `web`. No direct Rust `include_bytes!`, `include_str!` or `include!` references appeared in the engine, extractor or tests. A limited scan found 186 flat numeric lists with at least four entries (decimal and hexadecimal, including signed values). Comparing candidate byte and big-endian word encodings with local files found these exact whole-resource matches.

   | Location | Finding | Action |
   | --- | --- | --- |
   | [Synthetic quadrants and mirroring](../../src/world/geometry.rs#L946) | Both fields match their corresponding movement resources, 8 and 4 bytes. | Express the synthetic coordinate system through axis signs and rotations. Keep one production bearing algorithm. Test its table inputs separately with deliberately different, valid, invented mappings. |
   | [Synthetic yard offsets](../../src/world/geometry.rs#L984) | The four words match the complete 8-byte construction resource. | Visit a square by row and column from its lower-right corner. Reuse the [existing validation rule](../../src/world/geometry.rs#L519). Keep pack validation at the boundary. |
   | [Walls](../../src/world/map.rs#L371) and [shroud](../../src/world/map/shroud.rs#L34) | The same cardinal steps serialize like the movement resource for spice neighbors. | Derive linear steps from compass directions and map width. Keep mask bit order, horizontal row crossings and the separate [wrapped reveal order](../../src/world/map/shroud.rs#L84). |

   Equality alone cannot establish origin. A [synthetic RGBA expectation](../../src/presentation/startup/tests.rs#L122) also matched unrelated four-byte animation files. Review short matches in context. Never evade a match by splitting, permuting or regenerating a copied table. The numeric scan misses computed values, some nested literals, strings and transformed fragments. It cannot certify the tree or compiled artifacts as clean.

2. **Close the test gap.** [Synthetic geometry](../../src/world/geometry.rs#L929) constructs the struct directly. Its turn values include entries outside the [loader range](../../src/world/geometry.rs#L447), and its spice order differs from the [validated compass order](../../src/world/geometry.rs#L497). Keep adversarial states in explicitly named tests and exercise normal fixtures through shared validation. Derive geometric invariants from the grid and use independent inputs for configurable fields.

   Separate two kinds of fixture. For configurable tables, feed authored values through validators shared with [Geometry::load](../../src/world/geometry.rs#L407). For fields with a single valid encoding, test the geometric rule directly and check actual pack acceptance only in the local suite. Avoid committing a serialized copy of the required values. Run the same semantic checks on the ordinary in-memory fixture. Before changing a fixture used by many tests, list affected assertions and isolate expected fixture-only differences. Do not update unrelated expectations in bulk.

   **Audit coverage.** The [ignored fixture audit](../../src/test_fixtures.rs#L752) compares selected complete buffers by length and hash. It misses partial matches and checks [malformed geometry](../../src/test_fixtures.rs#L853) without serializing all synthetic fields. Add a data-independent CI check for embedded files, generated includes, binary additions and opaque literal blocks in application, extractor, tests and web sources. Exercise it with invented byte sequences, including a slice hidden inside a longer buffer. Require a short provenance explanation for flagged data. Review [source-check](../../tools/source-check/src/main.rs#L58) and [CI](../../.github/workflows/source-quality.yml) as integration points. Their current layout, documentation and test checks do not establish provenance.

   Run a separate local audit over source literals, generated fixture buffers and packaged artifacts. Compare full resources including short tables, then sliding windows against the local ROM and extracted files, checking both byte orders and verifying hits byte-for-byte. Start with 16-byte windows for triage and review shorter semantic tables explicitly. Report locations, lengths and disposition only. Keep inputs, comparison indexes, captures and dumps out of Git, logs and CI artifacts. A confirmed fragment blocks delivery regardless of length.

3. **Split web packaging and its callers together.** [The builder](../../tools/build_web.py#L76) currently reads the pack inputs before compilation and [writes the archive](../../tools/build_web.py#L108) into the web root. An ignored output directory can still distribute game data.

   - Build the WASM, loader, HTML, audio scripts and notices into a fresh allowlisted directory. Preserve [guarded artifact consumption](../../tools/build_web.py#L112). Reject a nonempty destination containing a stale pack without deleting user files. Keep the native directory adapter. Move [manifest verification and packing](../../tools/build_web.py#L44) to a separate local command with output outside the served tree.
   - Replace the [automatic download](../../src/bin/play.rs#L50) with explicit local file selection. Check the [bundle size limit](../../src/assets/bundle.rs#L8) before copying the file into WASM and retain decoder validation. Handle cancellation and retry before [launch](../../src/bin/play.rs#L115), which currently returns on load failure. Open audio only once after successful loading.
   - Update the [full-suite input check](../../tools/test_coverage.py#L21), [browser runner](../../tools/test_coverage.py#L222) and [smoke harness](../../tools/smoke_web.cjs#L131) in the same change. The full suite should pass the pack via the file chooser. Remove it from the [served routes](../../tools/smoke_web.cjs#L15). Update the [build instructions](../../README.md#L184) and [distribution notes](../../LEGAL.md#L23) to match the new layout.
   - Add a public browser check with no local data. Assert no request for a pack, then exercise cancellation, an oversized synthetic file, a malformed file and return to the chooser. Verify a successful retry locally. Build twice, including a destination prepopulated with an invented stale pack. Check the output inventory in both cases.

**Exit gate.** From a clean checkout without `rom/` or `assets/`, build native and web applications and run the public suite. Inspect output inventories, including test binaries. Run the local audit independently and resolve every material match. The default package must contain zero game resources. If the split fails, withhold packaging until fixed.

## P0 · Make regressions observable

[The 120-tick replay](../../src/world/scheduler/replay_tests.rs#L38) compares two runs of the same code. A deterministic error can pass both. It copies the full issued unit and building histories into each sample and paints every tenth tick. Keep it as a short repeatability test. For longer runs, compare the baseline and candidate with identical authored inputs, streaming compact per-tick digests. Do not retain or hash the entire history every tick in the timed path.

- Compare record counts before [pairing samples](../../src/world/scheduler/replay_tests.rs#L120), including end-of-stream in the long runner. A truncated run can otherwise match the whole common prefix. Exercise an early stop and an extra final record.
- The [fixture module](../../src/lib.rs#L18) is test-only. Provide a dedicated test harness for native and browser comparisons and keep it out of shipped targets. Give both revisions the same fixture version, seed, input schedule, audio settings and viewport. Cover direct mission entry and campaign reload in addition to the [manually initialized replay](../../src/world/scheduler/replay_tests.rs#L38).
- Encode fixed-width logical values in a specified order, sort unordered collections by stable keys and exclude addresses, capacities, wall time and native pointer sizes. Emit phase digests in the untimed correctness run. Rerun only the first differing interval with field-level diagnostics. Keep per-target pixel and audio comparisons distinct from cross-target simulation checks.

- Compare actor order, committed changes, blocked actor and retry, clocks, RNG, script state, admissions, map changes, contacts, inputs, sound commands and outcome. Compare every display observation separately, including camera, image publication, palette and pixels. On mismatch report the first tick, phase and field. Keep local game runs transient.
- Add synthetic workloads for stationary and moving units, repeated creation and retirement, dense effects, route failures, menu return, camera motion and a one-second stall. Include the [blocked retry](../../src/world/scheduler/tests.rs#L373) and [interrupted actor](../../src/world/scheduler/tests.rs#L178) paths. First demonstrate that changing a rounding boundary or consuming an extra random draw is detected.
- For performance claims in any phase, alternate at least five release runs per version per target after warm-up. Record revision, toolchain, target, browser, hardware, seed, logical inputs and effective refresh. Separate timing from allocation tracing. Compare median, run spread, p95 and p99, peak memory and operation counts. Repeat the historical 90,000-tick churn profile and 50/60/120 presentation requests. Measure time spent against the 20 ms tick and actual display interval separately. Treat overlapping timings as inconclusive. Do not claim a speedup for a readability change. Reject repeatable tail regressions. Measure performance changes with a fixed RNG version, so a different mission workload cannot masquerade as a speedup.

## P1 · Reduce work per actor and per changed picture

### 1. Measure map copies and retained history separately

[Each scheduler transaction](../../src/world/scheduler/frame.rs#L168) clones the world, including the [4,096 cells and restoration layer](../../src/world/map.rs#L246). The [unit loop](../../src/world/scheduler/frame.rs#L305), final contact drain and building visits repeat this work. For T transactions, the two vector payloads alone account for `T × 4096 × (size_of::<TerrainCell>() + 1)` bytes of logical copying. This fixed term cannot explain the slope with mission age.

**Measured cost per snapshot.** Release layouts gave 56 bytes per cell on arm64 and 32 on wasm32. Including restoration bytes, the two vectors alone copy 228 KiB and 132 KiB respectively. On M1, cloning and dropping an unchanged initial Atreides world took 5.73 µs at stage 1 and 9.18 µs at stage 9. Map-only medians were 4.47 and 5.44 µs. These are separate, overlapping costs. Each median covers nine batches of 4,096 after warm-up, alternating the order. The stages differ in content and do not model aging.

Count the remaining allocations after map sharing. A [world clone](../../src/world.rs#L293) also copies the [mission strings and setup list](../../src/mission.rs#L527), rosters and pending events. Vary setup size separately from actor history. Share immutable setup data only if it still contributes materially and the public mission API can be preserved. Keep mutable mission conditions local to the trial.

**Remove redundant snapshots first.** Count world clones before and after each change. Retain a transaction for standalone callers. Require one fewer clone per affected nested call, unchanged committed state and RNG, and no extra draw on retry.

1. The [building visit](../../src/world/scheduler/frame.rs#L362) already holds a trial world when it calls [building_economy_tick](../../src/world/construction/production.rs#L446). That wrapper clones again even on an idle tick. Expose `economy_inner` only within the world module and call it directly from the visit. Preserve sight capture and automation order. [Test](../../src/world/scheduler/gameplay_tests/construction.rs#L5) that `Ok(EconomyTick::Blocked)` can commit and a later script error rolls back the entire visit.
2. The [team pass](../../src/world/scheduler/frame.rs#L186) can still copy the world in [callbacks 5–7](../../src/world/teams.rs#L686). Split rally, target search and attack into transactional wrappers and private bodies. Keep the [live script exchange](../../src/world/teams.rs#L784) around callbacks. Test no target, [existing orders](../../src/world/teams/tests/command_tests.rs#L310), nested orders and [interrupted execution](../../src/world/scheduler/gameplay_tests/resumption.rs#L13).
3. The read-only [MCV placement query](../../src/world/construction/placement.rs#L456) clones the world to ignore one registration. Give placement a local view of that cell with the same [target clearing semantics](../../src/world/map.rs#L170). Compare occupied, shared and edge cells. Leave the script's four-origin search separate.

Keep [order replacement](../../src/world/construction/production.rs#L283) transactional. Returning `Ok(false)` can discard a tentative cancellation or commit it after allocation fails. Cover both outcomes, including [allocation failure](../../src/world/construction/production/lifecycle_tests.rs#L313) before sharing that transaction.

**Then measure the remaining copies.**

- Count transactions by phase, dirty cells, map clones, actor page references copied, pages detached and records examined. Vary retired count at fixed live population, then live population at fixed history. Measure successful and aborted transactions.
- If map payload copies remain material, trial separate `Arc<Vec<_>>` storage for cells and restoration data. This preserves the [public slice API](../../src/world/map.rs#L387). Use copy-on-write on actual changes. [Spice painting](../../src/world/map/spice.rs#L70) changes the restoration layer too. [Admission rebinding](../../src/world/map/registration.rs#L170) currently visits every cell mutably, including on [new field reservations](../../src/world/allocation/admission.rs#L105). Search read-only first and detach only for matches. Test no writes, a single write, broad reveals, shared markers and rollback after both layers changed. Require zero payload copies for read-only trials. Consider page storage only if sparse writes still dominate and callers of the slice API have a migration path.
- [Actor pages](../../src/world/actor_records.rs#L173) contain 32 records. Cloning their directory scales with pages issued, and matching scans still visit old pages. [Building operand rebinding](../../src/world/allocation/admission.rs#L327) requests mutable access to every allocated unit even when no target changes. Narrow its predicate to matching operands before requesting mutable access. Measure [release scans](../../src/world/combat/damage/release.rs#L231) separately. Retained cargo links and references can outlive active membership. Test release, vacancy, reuse and stale operands. Keep IDs and retry boundaries stable.

### 2. Eliminate temporary sprite images before changing the renderer

[The mission raster loop](../../src/presentation/live/frames.rs#L121) reuses priority and occupancy masks. [Each piece](../../src/battlefield/sprites.rs#L185) still allocates RGBA, resolves a tile per pixel and passes the buffer to a [second pixel loop](../../src/presentation/live/render.rs#L15). The [encoded dimensions](../../src/battlefield/sprites.rs#L124) bound a piece at 32 × 32 pixels, or 4,096 RGBA bytes.

1. Reuse one scratch buffer per painter and keep the owned preview API. Require zero heap allocations for individual piece buffers after warm-up. Compare partially clipped, flipped, transparent and overlapping synthetic pieces, including missing tiles.
2. If decoding still dominates, resolve each tile once and clip spans before painting. Validate the whole piece before writing so a missing late tile still discards the entire piece. Preserve column-major indexing and the rule that the first opaque sprite claims occupancy even behind a higher-priority plane.
3. Profile [publication](../../src/presentation/live/frames.rs#L509) separately. Cloning the prepared `Arc` and then calling `Arc::make_mut` in the observed image branch copies the snapshot even without bank changes. Six HUD roles can each rescan the piece list. Trial immutable prepared geometry with a small set of image references frozen at publication. Compare [late bank changes](../../src/presentation/live/frames/tests.rs#L661), [partial HUD writes](../../src/presentation/live/images.rs#L360), radar quadrants and retained cursor pixels. Never resolve an old publication against the latest mutable banks.

## P1 · Replace machine arithmetic where equivalence is clear

The integer checks below used independent Python models. Port the comparisons into synthetic Rust tests before replacing code. Measure speed separately from equivalence.

| Current operation | Proposed Rust change and acceptance test |
| --- | --- |
| [HealthRatio::scaled_fraction](../../src/mission.rs#L352) repeatedly halves both terms with upward rounding. The result feeds [power](../../src/world/economy.rs#L257), production and scripts. | For `n = u32::from(health) * 256`, use `s = 16u32.saturating_sub(n.leading_zeros())`, then `d = u32::from(maximum).div_ceil(1u32 << s)`. Divide `n >> s` by `d` with `checked_div`, preserving `u16::MAX` for a zero denominator and final narrowing. At most eight shifts occur, all exact for the numerator. Repeated ceiling division composes for powers of two. The model agreed for all 1,114,112 pairs of every health value and 17 maxima (0–3, 127–128, 255–257, 511–513, 999, 32,767–32,768 and 65,534–65,535). Direct wide division changes the result for maximum 257 and health 256 from 254 to 255. |
| [Cargo HUD scaling](../../src/presentation/live/hud.rs#L547) shifts both values until storage fits 11 bits. | Use `s = 21u32.saturating_sub(storage.leading_zeros())` and shift both original unsigned values once. Preserve the credits cast before shifting, minimum of one and [bar wrap and boundary rules](../../src/presentation/live/hud.rs#L63). Test zero, 2047/2048, every power of two, negative balances and the maximum storage value. |
| [Cell distance](../../src/world/geometry.rs#L216) rounds down. [Tile distance](../../src/world/map.rs#L380) constructs two centers and rounds up. | Widen axis `abs_diff` values to `u16`. Use the longer axis plus half the shorter, with `short / 2` or `short.div_ceil(2)` respectively. All 4,096 absolute delta pairs agreed for the rounded form. Keep distinct names and leave [signed wrapping impact distance](../../src/world/geometry.rs#L131) separate. |
| [Orientation::advance](../../src/world/motion.rs#L73) branches to normalize the byte difference before taking its magnitude. | Take the minimum of the two `u8::wrapping_sub` distances and widen for the step comparison. All 65,536 byte pairs agreed. Keep [request_word](../../src/world/motion.rs#L49) separate because high bits and half-turn direction affect the sign. |
| [Bearing](../../src/world/geometry.rs#L619) linearly searches 32 [strictly descending thresholds](../../src/world/geometry.rs#L431). | Use `partition_point` for the threshold search only. Keep the current external component tables and displacement arithmetic. See measurements below. |
| [Elapsed campaign time](../../src/campaign/statistics.rs#L26) emulates division overflow and sign extension. [Report capture](../../src/campaign/result.rs#L54) and two later paths calculate it again. | For total minutes below 32,768 use ordinary quotient and remainder by 60. Centralize conversion, keep the public API and isolate the legacy branch for larger values. Test both rates, hour changes, 32,767/32,768 and 65,535/65,536 minutes. Removing overflow behavior entirely requires a decision about long campaigns. |

### Geometry decision and measurements

Replace only the linear scan in `Geometry::bearing` with the following expression.

```rust
let index = self.thresholds.partition_point(|&t| u64::from(t) > ratio) as i32;
```

The first threshold less than or equal to the ratio wins. If none qualifies, the slice length gives 32. Preserve the integer ratio, zero and axis handling, quadrant reflection and [cell direction](../../src/world/geometry.rs#L605). Read [sine and cosine](../../src/world/geometry.rs#L650) from the existing externally supplied tables. Keep [scalar and fixed displacement](../../src/world/geometry.rs#L676) distinct, including rounding and overflow behavior. For a combined angle and offset, reuse the same displacement function with the selected bearing. Do not embed or regenerate the tables.

Median nanoseconds per call including loop overhead, with uniformly sampled integer deltas.

| Operation | M1 native | Chromium WASM |
| --- | ---: | ---: |
| Bearing, linear scan | 11.12 | 15.51 |
| **Bearing, `partition_point`** | **4.43** | **6.68** |
| Bearing, rounded `atan2` | 25.50 | 30.36 |
| **Loaded sine and cosine pair** | **0.40** | **0.60** |
| Rounded `f64::sin_cos` | 9.25 | 30.33 |
| Linear bearing + current scalar displacement | 11.61 | 17.93 |
| **Selected bearing + current scalar displacement** | **8.00** | **11.22** |
| Direct `atan2` + `sin_cos` and displacement | 35.84 | 65.58 |

The combined path took 31% less time on native and 37% less in Chromium on this input. With one quarter each horizontal, vertical, diagonal and uniform, bearing alone improved from 6.46 to 3.88 ns and 9.19 to 5.72 ns respectively. Combined times changed from 7.61 to 7.21 ns and 10.05 to 10.27 ns. Chromium ranges overlapped (9.82–13.83 vs 9.79–13.86 ns). There is no clear combined benefit there. Measure actual mission input frequencies before attributing frame gains.

**Reproduction.** Use Rust 1.91.0, optimization level 3, one codegen unit, arm64 macOS and wasm32 in headless Chromium 160.0.8195.19. Time isolated kernels on 8,192 synthetic inputs per distribution, deltas from −16,383 to 16,383 and magnitudes 1–5,120. Load external data and generate inputs outside timing. Warm twice, then rotate kernel order for nine runs of 384 passes each. Compare checksums. Linear and partitioned variants agreed on both targets. Native comparison against the engine agreed on all 32,513 cases across both sets and the full −63…63 square including zero. Also test equality and ±1 at every threshold with invented descending inputs in CI.

**Why direct trigonometry is risky.** Using the verified local data only in memory, the review compared a model of the current bearing calculation with `atan2(dx, -dy)` scaled to 256 heading units per circle, rounded to the nearest heading and wrapped. Across nonzero integer deltas in −63…63 on both axes, **7,440 of 16,128** headings differed. Rounding sine and cosine at amplitude 127 differed from the corresponding loaded values at **148 of 256** indices each. These counts describe the tested formulas. They do not measure gameplay frequency.

### Production rounding affects actual spending

[Production](../../src/world/construction/production.rs#L586) reuses the health calculation with cost and duration. Plain wide division agreed for all 18,248 health inputs checked across the local catalog. It changed two unit production rates. Keep the exact loop-free reduction above for both uses. Name the shared operation by its fixed-point scale and give health and production separate wrappers.

- [Work remaining](../../src/world/construction/production.rs#L340) starts at duration × 256. A full-health player factory advances by 256 each economy visit. The rate is in 1/256 credit units. Each visit [carries the low byte](../../src/world/construction/production.rs#L593) into the next charge. Completion clears the remainder without settling against the listed cost.
- For both affected orders, two upward halvings change the divisor from 26 to 13 to 7. With the numerator divided by four this acts like dividing by 28, while the order still finishes in 26 visits. A controlled run through the engine's request and economy methods confirmed the debits. Direct division in the comparison model would charge 57 and 42 more credits (+7.68% and +7.54%). This assumes sufficient funds, zero starting carry and full player speed. A visit is not a display frame.
- In synthetic tests choose invented costs on both sides of each shift boundary and durations with odd intermediate quotients. Check each debit, remaining work, [cancellation and retained fractions](../../src/world/construction/production.rs#L218), restart, low funds, damaged buildings and AI speed limits. Treat any change to total spending as a balance decision.

Keep [midpoint](../../src/world/geometry.rs#L173) flooring for negative odd sums and preserve [signed and unsigned deadline comparisons](../../src/world/scheduler/clocks.rs#L25).

## P2 · Isolate legacy constraints and simplify the host

| Coupling | Decision and proof required |
| --- | --- |
| [Marker slots](../../src/world/map/effects.rs#L281) alternate in groups of eight. A neighboring building can [suppress a panel refresh](../../src/world/construction/status.rs#L340) based on its sprite slot. | The renderer has no physical reason to tie panel state to slot parity. Extract this predicate first. Compare a version that always refreshes a resident marker on return, including reuse after release and [preserved latches](../../src/world/construction/status/tests.rs#L334). Retire slot bookkeeping only after checking all consumers and approving the visual difference. |
| [Campaign deployment](../../src/campaign/briefing/deployment.rs#L10) budgets 4,488 bytes per observation. [Region allocation](../../src/campaign/briefing/deployment.rs#L393) has four slots with a special case for one region. | Separate prepared image storage from the visible transition clock. Keep the [partial redraw](../../src/campaign/briefing/deployment.rs#L414), region timing and zoom sampling identical. Where no intermediate output is observable, swap completed buffers instead of simulating transfers. Changing sequence duration or overlap is a separate presentation choice. |
| [Terrain admission](../../src/world/map/construction.rs#L243) still checks 163 animations. [Effect creation](../../src/world/map/effects.rs#L432) counts only eligible clips and treats the first duration specially. | Keep the admission rule because rejection suppresses a terrain edit. Count eligible clips incrementally only if profiling warrants it. Check 162/163/164, same-origin replacement, newest timer, expiry and removal against a full recount. Preserve [animation order](../../src/world/map/effects.rs#L464) if replacing the two reversals with reverse iteration and stable compaction. |
| [Route cache and search](../../src/world/route.rs#L95) use 16 cached directions, a 39-step request and 128-step detours. [Obstacle search](../../src/world/route.rs#L327) builds a tree of visited probe states. | Reuse queue capacity with `clear` and `extend`. Benchmark fixed inline storage separately. Keep lookahead and replanning cadence. For frequent detours, try a two-phase bitset for in-map probes with a sparse fallback for signed exterior probes. Preserve the 8,192-state guard, callback order and tie choice. Exercise [cycles and smoothing](../../src/world/route.rs#L485). |
| [Field registration](../../src/world/visibility.rs#L698) clones a unit. [Unregistration](../../src/world/map/registration.rs#L111) builds a positions vector. Both collect [small footprints](../../src/world/geometry.rs#L561). | Snapshot only cell, owner, kind and history before callbacks. Chain the current position and optional trail. Iterate probes directly with an owned collecting wrapper for existing callers. Preserve west-edge borrow, the initial origin sentinel, consecutive duplicate suppression and [contact order](../../src/world/map/live_tests.rs#L4). |
| [Host::step_gameplay](../../src/bin/host/gameplay.rs#L15) spans about 700 lines despite [separate fade transitions](../../src/bin/host/panel_transition.rs#L146). It consumes texture flags on entry and handles input, simulation, recovery, audio and several asynchronous exits. | Extract panel input, one gameplay tick and presentation decisions in separate changes. Represent the texture owner as a single state if tests confirm mutual exclusion. Test zero and multiple ticks, neutral input, click during fade, halt, restart, resize and panel return. Check exactly one consumption per edge and the correct outgoing picture at each exit. Port critical [device-dependent tests](../../src/bin/host/tests/pointer.rs#L134) to synthetic input and a fake presenter. |

Keep [allocation quotas and first-free order](../../src/world/allocation.rs#L150), the 64-cell addressing rules and the logical display tick. They affect available actions, script operands or observations. Keep platform details at the boundary with explicit conversions between physical positions, [script coordinates and effect indices](../../src/world/geometry.rs#L69). Test suspended actors and row edges before consolidating any helper.

## P2 · Migrate the random stream without changing range weights

### Stock replenishment

**Player impact.** [Stock replenishment](../../src/world/scheduler/frame.rs#L144) tries one type every [1,800 active ticks](../../src/world/scheduler/clocks.rs#L136). An absent type or a stock of ten consumes the attempt. There is no second pick. At [20 ms per tick](../../src/bin/frame_clock/mod.rs#L4) this is about 36 seconds of [active play](../../src/world/scheduler.rs#L322). Only stock changes here. [Pricing](../../src/world/starport.rs#L301) uses separate draws. A scan of the 27 initialized local scenarios found stock entries in 13. Only two of the five favored indices were stocked in those scenarios.

| Per-type chance per attempt, assuming uniform bytes | Current mask | Uniform type selection |
| --- | ---: | ---: |
| Each index from 11 through 15 | 6.25% | 3.70% |
| Each other index | 3.125% | 3.70% |

For an empty Trike or Quad stock slot, the chance of at least one restock over 16 attempts is about 64%. For a sold-out Tank or Harvester it is about 40%. Uniform selection would put each at 45%. These estimates use `1 - (1 - p)^16` with independent draws over roughly ten minutes of active play. The other three favored types had no stock entries. Selecting them cannot unlock a new product. An [empty stock entry](../../src/world/starport.rs#L326) can still be replenished.

[Range selection](../../src/world/scripts.rs#L524) consumes one byte and repeatedly clears high bits until the result fits. For 27 choices, the low five bits give 0–31. Values 27–31 fold onto 11–15. An exhaustive sweep of all 256 input bytes gave 16 inputs per favored index and 8 per other index. This is a general mapping effect. The code provides no evidence of a deliberate type preference. A uniform replacement would reduce refill opportunities per favored type by about 41% and increase them for each other type by about 19%. Under independent draws, expect 16 vs 32 attempts per additional unit while eligible, changing to 27 for all types. Actual mission draws interleave with other systems.

### Decision · use a native Rust generator and preserve `GameRandom::range`

Replace the mission’s three-byte feedback generator with a modern, explicitly seeded native Rust PRNG behind `GameRandom::next_byte`. Keep `GameRandom` as the owner of the stream. Choose a fixed, versioned algorithm with portable integer operations, a small clonable state and identical byte order on native and WASM. Define seed expansion, byte extraction and the position of any buffered bytes. Snapshot them together for [rollback](../../src/world/scheduler/frame.rs#L168). Avoid global randomness. The [current generator](../../src/world/scripts.rs#L472) enters a cycle of 419,430 draws one step after [cold start](../../src/startup.rs#L24). Switching streams changes individual outcomes and historical seed sequences.

**Keep the existing `range` implementation.** Use the new generator only as a byte source. Retain the [Rustdoc explanation](../../src/world/scripts.rs#L511) of the gameplay impact of masking. Consume exactly one logical byte per call, even for a singleton. Preserve inclusive bounds, wrapping, high-bit masking and the existing 0–255 result of zero. A uniform library sampler would change the probabilities below and may consume extra draws. The current weighting follows index position. No check for vehicle weight or class is involved.

The following examples enumerate all 256 equally likely input bytes. They describe individual draws before retries, occupancy filters and later script decisions. Realized frequencies also depend on the stream and the game state.

| Consumer | Current behavior | Effect of switching to uniform range selection |
| --- | --- | --- |
| [Unit idle behavior](../../src/world/host/orders.rs#L606) | A roll of 0–2 out of 0–10 requests a turn for eligible movement classes on 18.75% of calls. | 27.27% would request a turn. The branch itself consumes two more bytes. |
| [Starport prices](../../src/world/starport.rs#L302) | Two draws from 0–50 favor 19–31. With independent bytes the multiplier falls in 100–120% of base cost on 40.77% of rolls. | 36.95% would fall in that interval. Both methods average 110% before credit rounding. |
| [Transport entry](../../src/world/transport/spawn.rs#L83) | On the full map each variable coordinate 31 or 32 has twice the weight of each other coordinate in 1–62. On the centered map all 32 positions have equal weight. | The full-map preference would disappear. Rejected cells still affect final placement. |
| [Idle building animation](../../src/world/construction/animation.rs#L72) | The three visual rotation outcomes have weights 25%, 50%, 25%. The middle result holds the current image. | Each would occur one third of the time. This draw only changes the displayed tile. |
| [Camera shake](../../src/world/camera.rs#L155) and [music selection](../../src/audio/dispatch.rs#L188) | For 0–4 the three inner values each get 25% and the endpoints each get 12.5%. | Each would get 20% before camera bounds or music repeat rejection. |

The same mapping drives [UNIT script callback 23](../../src/world/scripts.rs#L600), [briefing animation](../../src/campaign/briefing/text.rs#L164), [production panels](../../src/world/control/product.rs#L102) and [market animation](../../src/world/starport.rs#L110). The bounds determine the bias. Ranges of size 1, 2, 4, 8, 16, 32, 64 and 128 have equal weights for uniform bytes, including the [team angle offset](../../src/world/teams.rs#L633) and [result flag](../../src/campaign/result.rs#L284). Other consumers, including [harvesting](../../src/world/spice.rs#L106), [team scheduling](../../src/world/scripts.rs#L539) and [random motion](../../src/world/geometry.rs#L739), draw bytes directly. They will see the new sequence regardless of the range policy.

### RNG exit conditions

**Block the PRNG switch until both state comparisons have been removed.** The two searches below detect a return to a previous generator state. The same byte or cell can occur many times before that happens. Neither repeated output nor a failed attempt proves that the search space is empty.

| Search | Current stopping condition and failure mode | Replacement |
| --- | --- | --- |
| [Transport, `World::spawn_cell`](../../src/world/transport/spawn.rs#L118), modes 0–5 | After a failed coordinate draw, save the RNG state. Stop on a valid candidate or a return to that state. The [initial feasibility check](../../src/world/transport/spawn.rs#L110) handles a full region, but cannot guarantee that the draws will visit its sole free cell. | Keep the existing candidate predicate. Try at most 32 random coordinate pairs, then scan once in row-major order starting after the last rejected position and wrapping at the end. Return the first valid cell. Return `Pending(Transport)` without committing draws if none exists. |
| [Fremen group origin](../../src/world/palace.rs#L351) | Each iteration calls `spawn_cell` twice, combines X from the first cell with Y from the second and rejects a visible origin. The outer loop also waits for a repeated RNG state. Bounding the inner loop alone leaves this loop unbounded. | Try at most 32 pairs of cell searches. If either the inner or outer budget runs out, scan the mode-4 domain once for an eligible off-screen source cell. Use both coordinates of that cell for the fallback. Propagate `Pending(Transport)` for an empty domain and return `Pending(Palace)` when all eligible cells are visible. |
| [Music selection](../../src/audio/dispatch.rs#L184) | Redraw while the selector equals the last track. This compares output values. It already stops after 4,096 redraws and declines the transaction. A repeated failure can stall [input and display](../../src/world/scheduler/session.rs#L473). | Keep the existing cap and failure semantics for the PRNG migration. Test a constant selector and a change on the last allowed draw. If recovery is desired, handle it separately by choosing another eligible track deterministically or deferring playback without stalling the simulation. |

**Search details.** The proposed 32-attempt budgets are tuning parameters. They switch to exhaustive search, never directly to failure. Preserve the [mode bounds and packed offsets](../../src/world/transport/spawn.rs#L83), active-map and occupancy checks, and the rule that a fixed axis consumes no draw. Modes 6 and 7 already use [five passes](../../src/world/transport/spawn.rs#L60) and may return `Ok(None)`. Leave them alone. Reuse the transport scan for the empty-region decision instead of scanning before every draw and again after exhaustion. Keep random attempts on a trial RNG and commit only on success.

The [viewport](../../src/world/scripts.rs#L405) is rectangular. If every eligible source cell is visible, every combined X/Y pair is also visible. If a source cell is outside, pairing it with itself supplies an off-screen origin. This permits one linear fallback scan without enumerating all pairs. A synthetic 3 × 3 model confirmed equivalent existence results for all 512 eligible-cell sets and 36 nonempty rectangular viewports (18,432 combinations). Repeat this as a property test. It establishes feasibility only, not equal probabilities. On the normal path preserve the two independent draws, including in [edge positioning](../../src/world/transport/spawn.rs#L328). Do not silently add a final occupancy check to the composed coordinate. Off-screen selection applies to the group origin before [individual offsets](../../src/world/palace.rs#L385).

Bound nested work as well. Factor out a bounded random probe that reports exhaustion to its caller. The caller owns the single fallback scan. A Fremen request then performs at most `32 × 2 × 32 = 2,048` random candidate checks and one scan of at most `62 × 62 = 3,844` positions. The scan consumes no extra random bytes. Instrument attempts, candidates scanned and fallback frequency on sparse and saturated maps. With one valid slot among 62 equally likely choices, 32 independent attempts miss it about 59% of the time. The real weights vary, and a cyclic scan can favor cells after long occupied stretches. Compare the fallback distribution and tune the budget before release.

**Already bounded.** [Range masking](../../src/world/scripts.rs#L528) and [random displacement](../../src/world/geometry.rs#L746) reduce one sampled byte at most eight times. Neither waits for a new random value. [Team staging](../../src/world/teams.rs#L498) has four attempts. [Facility exit](../../src/world/refinery.rs#L241) uses a bounded traversal after one random starting index. Retain their draw order and limits.

### PRNG migration and regression tests

1. **Freeze the mapping.** Supply controlled bytes through a test-only input or a pure helper shared with `range`. Compare all 16,777,216 byte and bound combinations with the pre-change mapping. Include reversed bounds, singleton ranges, full span and wraparound. Verify exactly one byte consumed per call. Keep current-stream replays identical during this step.
2. **Decouple tests from short cycles.** The [transport test](../../src/world/transport/spawn/tests.rs#L257) and [Fremen test](../../src/world/palace/tests/target_tests.rs#L333) expect failure under an old repeating seed even when a legal position exists. Replace that expectation with successful fallback under a constant byte source. Use truly blocked fixtures for failure and keep the [scheduler rollback](../../src/world/scheduler/gameplay_tests/resumption.rs#L312) assertions. Test the last permitted attempt, one valid cell, no valid cells, visible-only candidates, blocked retries and a later successful retry. On failure preserve RNG, world, palace charge and actor count. Check [music rollback](../../src/world/scheduler/gameplay_tests/resumption.rs#L394), [result music](../../src/world/scheduler/results/tests.rs#L38) and [host recovery](../../src/bin/host/tests/frame_recovery.rs#L630) with controlled draws. Keep the tests independent of the chosen generator algorithm.
3. **Migrate the state API and its callers.** Separate [seed construction](../../src/world/scripts.rs#L489) from [state inspection](../../src/world/scripts.rs#L495). Keep a documented conversion for the current three-byte seed input. Compare complete snapshots for rollback. Replace [old byte-state expectations](../../src/world/transport/tests.rs#L684) with assertions about consumed draws and committed events. Ensure the replacement supports existing by-value copies or explicitly clone at each transaction boundary. If adding a crate, check the lockfile, [notices](../../LEGAL.md#L77) and WASM build without host entropy.
4. **Prove session continuity.** The [menu placeholder](../../src/startup.rs#L22) leaves the session stream at cold start. [Direct loading](../../src/world/scheduler/session.rs#L22) consumes constructor draws. [Scenario reload](../../src/world/scheduler/results.rs#L272) continues the previous stream. Test each path with audio enabled and disabled, preserving the order of music, input and camera draws within each configuration.
5. **Switch generators independently.** Require identical bytes, mapping and logical replay across native and WASM for a given algorithm version, seed and input schedule. Compare stock, price and idle frequencies across multiple seeds. Expect historical missions to diverge after the first different byte. Rebaseline only after the bounded searches and new-stream checks pass.

## P3 · Investigate only if the measurements point here

- **Browser startup.** [Bundle decoding](../../src/assets/bundle.rs#L48) copies every payload before [eager loading](../../src/assets.rs#L284) decodes 27 scenarios and keeps raw scripts alongside decoded programs. Index validated ranges in one backing archive and implement borrowed `resource_bytes` for its lifetime. Preserve duplicate, size, name and trailing-data checks. Compare peak WASM memory and time to first interaction. Keep error timing stable.
- **Audio.** [The mixer](../../src/audio/synth.rs#L263) computes one oscillator modulation input per sample. [FM voices](../../src/audio/synth/fm.rs#L405) evaluate pitch exponentiation per active voice when modulation is enabled. Measure active voices and time per 512-frame browser refill. Try sharing identical sensitivity calculations for that sample and hoisting constant feedback gains. Preserve sample ordering, callback-size independence and queue reset behavior. Compare synthetic PCM on the same target and count underruns during scroll and stalls. Retain the [copy before transfer](../../web/audio.js#L36) unless ownership changes.

## Delivery and rollback

| Order | Depends on | Acceptance |
| --- | --- | --- |
| 1. Data boundary | Current checkout | Review matches, replace data-shaped fixtures, split packaging and pass the clean-build and local audit gates. |
| 2. Reference runs | 1 | Compare two builds on identical synthetic inputs. Detect a deliberate divergence. Record timing spread without tracing. |
| 3. Exact arithmetic | 2 | Start with bearing search alone. Keep loaded components and displacement. Test each further operation separately on native and WASM with zero logical differences. |
| 4. Mission and rendering | 2 | Remove nested snapshots before changing map storage. Measure sprite work independently. Require repeatable gains and identical output. |
| 5. Bound random searches | 2, before 6 | Prove both nested searches terminate with a constant byte source. Compare against the old stream until the first fallback. Cover success, failure and rollback separately. |
| 6. Replace the PRNG | 5 and range contract tests | Pass byte mapping, session continuity and same-version native/WASM replay checks. Record a new synthetic baseline. |
| 7. Remaining changes | 2 and relevant profiles | Separate structural cleanup from changes to visible rules. Compare both revisions with the same generator. Review visual differences before enabling them. |

Run the [public and local suites](../../README.md#L87) during implementation. The first four commands require no game data. Public coverage on macOS still needs an audio output. Run the last two with separate local inputs and the required devices and browser. The current public suite does not test browser packaging. Add the data-free web build and browser check to CI when the split lands. Keep the current data-bearing web build local until then.

```sh
cargo run --locked -p openburseg-source-check
cargo test --locked --workspace
cargo test --locked -p openburseg --features graphical --bin openburseg
python3 tools/test_coverage.py public

cargo test --locked -p openburseg-extractor -- --include-ignored
python3 tools/test_coverage.py full
```

Revert a failed optimization independently. Stop on unexplained state, timing, image or sound divergence. If the new stream fails, revert the generator switch first and keep the bounded searches. Never restore a cycle-dependent exit while the long-period generator is active. Keep the data exclusion checks active during rollback. Never use copied reference data to make a comparison pass.
