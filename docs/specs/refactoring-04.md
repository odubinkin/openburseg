# Refactoring 04 — Battlefield rendering parity

**Implementation specification.** Baseline `graphics-refactoring` at `a09ba1a`. This proposal updates the battlefield requirements of [Refactoring 03](refactoring-03.md). It describes future changes. The [rendering audit](../render-audit.md) records existing checks.

Software Classic, Macroquad Classic and Macroquad Extended must show the same visible state at the same display observation. All three use one procedural radar outline and the same terrain rules. Classic keeps its 320 × 224 composition. Extended keeps its wider view, independent HUD scale and world filters. Neither mode needs to reproduce stale pixels caused by the original hardware's limited video memory.

## Scope and invariants

| Path | World and interface | Role in verification |
| --- | --- | --- |
| Software Classic | Logical camera, fixed HUD, CPU composition | Independent reference for updated Classic output and recovery |
| Macroquad Classic | Same camera and HUD, indexed GPU layers | Exact match to Software Classic before optional filters and window fit |
| Macroquad Extended | Clipped world projection, adaptive HUD, shared radar geometry | Compare world samples at equivalent coordinates and check each relocated element separately |

The scope includes the battlefield during mission entry, play, pause and production transitions, restoration, the flag ceremony and the final battlefield fade. Authored panels, banners, results and other full-screen scenes keep their existing layout. Loading and extraction changes are limited to retiring the obsolete radar indicator.

Preserve simulation ticks, command targets, script visibility and spawn rules, random draws, audio, save compatibility and mission outcomes. Keep the logical camera independent of window size. A wider view can show an arrival outside Classic where visibility permits. Resizing, repainting and reading a frame must never advance an animation or replay an event.

### Data boundary

Follow [the distribution rules](../../LEGAL.md) throughout implementation, verification and rollback. **No ROM fragment or extracted asset may enter Git in any form.** This includes converted or encoded data, reconstructed art, lookup tables, manifests, generated fixtures derived from game data, captures, pixel diffs and asset-bearing logs. Apply this to task records and test expectations too.

Use independently authored synthetic cases for checked-in tests. Load an optional user pack locally through the existing loader. Compare in memory with screenshots, traces and video recording disabled. Report only aggregate results and the first failing observation, layer and location. Keep local packs, derived baselines and diagnostics out of Git, CI artifacts and distributions. Review staged paths and contents before every commit.

## Delivery sequence

Each block ends with a separately reviewable result. Establish the comparison harness first, change the shared rules once, then measure optimizations against the corrected baseline.

| Block | Requires | Result | Gate |
| --- | --- | --- | --- |
| 01 | Current implementation | Repeatable three-path audit | Injected omissions and timing errors fail at the expected observation |
| 02 | 01 | One viewport indicator and retired cursor resources | Old and new packs work with the same outline |
| 03 | 01 | Common terrain publication | Equal visible cells and masks across the former coverage boundary |
| 04 | 01, 03 | Consistent projection and capture timing | Motion, shake, resize and restore stay aligned |
| 05 | 02–04 | Complete battlefield transitions | No change of view before the replacement screen |
| 06 | 02–05 | State and animation conformance | All required cases exercised on both map sizes |
| 07 | 06 | Measured rendering improvements | Identical output with demonstrated cost reduction |
| 08 | 06, 07 | Desktop and browser qualification | Evidence for every supported path and explicit remaining limitations |

## 01 — Establish independent comparisons

The current [Extended audit](../../examples/render_audit.rs#L623) compares one aligned publication against [a world-only reference](../../src/presentation/live/frames/scene.rs#L107). That reference excludes HUD roles except selection. The [local pack loop](../../examples/render_audit.rs#L586) compares Classic. Timing a sequence in Extended does not establish visual parity.

1. Run the same authored input stream through separate Classic and Extended histories. Compare the logical camera, display tick, events and simulation replay at each observation. Pin the published state before preparing more work. Render both Classic backends from the identical publication.
2. Exercise at least the existing 120 observations on all three paths. Include the scrolling interval, modal replacement, restore and reload. Add targeted sequences long enough to include every transition in block 06. Count actual occurrences of each state. An unvisited required case fails coverage.
3. Compare Classic RGBA bytes exactly. For Extended, compare every aligned world sample in the shared region before HUD composition. Include selection, effects, terrain priority and sprite occupancy. Test extra territory with an independent software crop at the same world coordinates and authored expected cells. A second live camera must never drive the simulation.
4. Compare HUD roles by visibility, source revision, phase, palette, anchor and final coverage. Check final composition at known overlaps, including the pointer. At fractional scales, derive expected samples from destination pixel centers and the documented sampling rule. Test filters separately from the unfiltered comparison.
5. Demonstrate that the harness detects a missing HUD role, a one-observation phase shift, a wrong priority bit, an off-by-one camera origin and a stale tile outside Classic. Report the first mismatch before aggregating totals.

Record the two intentional changes to the old reference separately for radar and terrain. Review any affected [replay expectations](../../src/world/scheduler/replay_tests/workloads.rs#L322) by field. Preserve unrelated ordering, visible phases and simulation checks. Update only independently authored expectations after explaining the difference. Keep software pixel composition independent of the GPU shader and tile traversal.

## 02 — Use one radar outline everywhere

[Extended currently skips the cursor sprite](../../src/bin/host/renderer/battle.rs#L144) and draws a [white viewport outline](../../src/bin/host/renderer/battle.rs#L299). Adopt that behavior in both Classic paths, including fallback and retained battlefield pictures. The outline identifies the displayed world rectangle. Moving the pointer alone leaves it stationary.

### Shared geometry and composition

- Use one pure geometry function based on [View::radar_rect](../../src/presentation/live/view.rs#L182). Supply the published camera, playable bounds, actual radar image rectangle and world extent. For Classic use the logical viewport and HUD coordinates before fit. For Extended use the displayed view and relocated HUD.
- Intersect the visible world with playable bounds. Map both edges through the radar row generator's region origin and stride. Preserve border cells on the full map and the centered region's different resolution. Use the same transform for inverse radar hits wherever clicks are supported. Exclude window margins.
- Produce four inside edges with a common rounding rule. Round the minimum outward toward negative infinity and the maximum toward positive infinity on the destination grid, then clip to the radar. Use one HUD pixel of thickness with a minimum of one drawable pixel. Fill a collapsed narrow span once. Avoid double shading at corners.
- Draw only when the published radar is visible. Compose radar imagery, outline, then the visible pointer. Fade white through the same published blackening steps as the battlefield. Keep the Classic filter over the completed image and the Extended filter over the world alone. Preserve the [white window pointer over clickable radar](../../src/bin/host/pointer.rs#L77), normal world cursor, selection marker and construction preview.
- Share geometry, visibility and fade logic. CPU and GPU adapters only fill the resulting spans. A retained picture must carry sufficient procedural information for redraw and recovery without searching for a matching palette entry.

### Retire the obsolete resource path

Remove the dedicated radar cursor frame and tile from [extraction](../../extractor/src/asset_export/presentation.rs), [HUD loading](../../src/presentation/live/assets.rs), pack requirements and fixture generators. Remove `UiRole::RadarCursor`, its ordering entry, [descriptor](../../src/presentation/live/descriptors/radar.rs), previous-pointer anchor, projection helpers used solely by that sprite, special-case skips and obsolete assertions. Check every caller before dropping parameters. Preserve the radar map frame, its animated quadrants, power sequence, row updates, house colors and all other cursor banks.

Fresh local exports omit both retired files. Existing directory and browser packs containing them remain usable without re-extraction. Ignore surplus entries while preserving normal validation of required resources. Never rewrite a user's existing pack. Test both layouts with authored inputs and verify that removing an unrelated required resource still fails. No legacy indicator switch or duplicate drawing path remains.

**Acceptance.** Move the pointer with a stationary camera, pan with a stationary pointer, change zoom and UI scale independently, and reach each map edge. Test disabled radar, power transitions, maximum coverage, fractional DPI, every fade step and recovery. Require exactly one outline when visible, zero when hidden and identical Classic pixels. A radar click must never issue a world command underneath it.

## 03 — Publish terrain from current visual state

[TerrainSnapshot::capture_view](../../src/presentation/live/terrain.rs#L628) currently applies [retained paint history](../../src/presentation/live/terrain.rs#L117) only to cells intersecting Classic. A stationary cell can change its rendering rule when the logical camera crosses it. This is a code-level risk. Reproduce each case with synthetic observations before classifying a visible defect.

Build one immutable terrain snapshot for the requested coverage at the publication boundary. Resolve every cell using the same rule regardless of camera membership, past scrolling, cache residency or backend. A given publication and world coordinate must always produce the same color, opacity and priority. Store only visible coverage plus explicitly required overlap. Keep caches disposable.

| Case | Required presentation | Regression check |
| --- | --- | --- |
| Full and partial shroud | Apply the current visibility overlay and its priority consistently, including previously untouched cells. Preserve legitimate high-priority effects. | Move a low sprite and an allowed effect across a shroud edge. Cold and warmed views must agree without revealing hidden units. |
| Restored ground | Show the restored material on the first publication that observes it. Keep the associated burst and subsequent spice changes on their own timelines. | Trigger a restoration with and without a later repaint. Holding still and scrolling away and back must converge immediately. |
| Impact redraws | Keep visible damage and timed effects. Discard residual writes whose only lifetime was waiting for a scroll strip. | Test a partial edge hit, a subsequent terrain change and expiry without moving the camera. No stale half-cell may remain. |
| Building ownership | Resolve the complete visible marker from current ownership, visibility and published animation banks. Clip only at the displayed boundary. | Move a building across each edge and the old inner boundary. Change owner, destroy it and restore a save. |
| Periodic terrain | Preserve published frame selection, missing-image behavior, deferred bank writes and palette timing. | Observe a full cycle and the first repeated frame, including redraws between ticks. |

Classify the producers of [terrain display changes](../../src/world/map.rs#L544) before removing their consumers. Represent a meaningful transient by its world position, publication and explicit end condition. Use the existing event or animation clock. Never invent a duration from scroll speed. If the lifetime is unclear, keep the event covered by a failing case until its behavior is resolved.

Retire the scroll-dependent paint masks, stale ground overrides and partial marker writes once equivalent visible events are covered. Remove unused display bookkeeping at its source where safe. Preserve event consumption order and save decoding. A performance cache may track dirty tiles, but dropping it and rebuilding from the same publication must produce identical pixels. No separate Extended terrain history is needed.

**Acceptance.** Hold a world point visible while it crosses each side of the logical viewport. Repeat with a cold cache, reversed pan, stationary camera, zoom, resize and save restoration. Compare cells, masks and composed pixels against the same published state. The logical boundary must be invisible.

## 04 — Align camera, capture and presentation

[Gameplay layout](../../src/bin/host/gameplay.rs) samples the last displayed camera before logical ticks. [Publication](../../src/presentation/live/frames.rs#L535) can advance before the [GPU projection](../../src/bin/host/renderer/battle.rs#L240) draws. Input and drawing therefore need explicit observation boundaries.

1. Resolve clicks against the view the player saw. Latch the world cell or HUD action once. Keep the logical camera and movement rules intact.
2. Carry view preferences and window dimensions separately from the camera. Compute capture bounds for the camera belonging to each prepared list. Pair the published sprites, terrain, world anchors, shake displacement and camera at publication. Capture the union needed for Classic recovery and Extended drawing.
3. After zero, one or several ticks, derive the displayed projection from the latest complete publication. Use it for terrain, sprites, effects, selection, grid placement, relative cursor and radar. The free mouse may track the window between observations. Use the published placement cell and validity together.
4. On resize or zoom, reproject available data without advancing time. If coverage is incomplete, keep the last complete view until a coherent replacement is available. Keep hit testing consistent with the displayed result. Never sample uninitialized margins or combine old sprites with a later world.
5. Request the correct region and coverage before [seeding a restored mission](../../src/bin/host/saves/mod.rs), as on initial entry. Invalidate resources from the previous generation. Restore the first visible publication without an intermediate Classic crop.

**Acceptance.** Replay slow pan, reversal, edge scroll, a radar jump, shake and return to rest, including two ticks per refresh and repeated idle draws. Check stationary landmarks and cursor anchors against the published camera at every observation. At map fit, clamp the visible bounds consistently. Preserve the shake timeline even on a fully constrained axis.

## 05 — Keep the battlefield through transitions

[Campaign results](../../src/bin/host/results.rs#L153) currently route the ceremony and battlefield fade through [a fixed-size picture](../../src/presentation/live/frames/scene.rs#L76) and [GPU screen targets](../../src/bin/host/renderer/screen.rs). This can change the crop even when the backend stays on Macroquad.

Use one battlefield presentation entry point for live play, [mission entry](../../src/bin/host/entry.rs), [panel transitions](../../src/bin/host/panel_transition.rs), pause, restoration, ceremony and the last battlefield fade. Pass the retained or newly published scene and its published palette step. Retain the outgoing image until a display observation replaces it. Apply every fade once, including the HUD and outline. Preserve flag motion and any continuing world effects. Do not generate an extra fixed-size picture on successful Extended draws solely for fallback.

Switch to the authored screen layout at its actual handoff, after black when the transition specifies black. On a device failure recover the same observation in Software Classic, including the outline and fade step. Do not dispatch input, advance a callback or resample mutable world state during recovery.

**Acceptance.** Compare the last live frame, first outgoing frame, each palette step and hold, first replacement, and first restored frame. Exercise victory and defeat, flag movement, skip or acknowledgement, production and pause in both directions, view changes while paused and load into a different region. Verify the active backend and world extent independently. A normal ceremony must retain Extended until the battlefield disappears.

## 06 — Prove state and animation coverage

Use the existing [single descriptor pass](../../src/presentation/live/descriptors.rs#L695) to preserve ordering and effect advancement before clipping. Record the observation of first appearance, frame changes, visibility toggles, last visible frame and removal. Exercise at least one full cycle plus wrap for loops and the complete lifetime for one-shot effects. Pause on a changing frame and repaint it twice. Both repeats must be identical.

| Family | Required cases | Compare |
| --- | --- | --- |
| Moving units | Facing and reflections, rough movement, harvester secondary image, transport and frigate, hidden body, lethal hit and release | Position, order, private and shared bank revision, pulse and visibility |
| Combat and terrain | Projectile, explosion, overlapping effects, dust present and absent, animated tiles, damage and restoration | First and last frame, cadence, priority, transparent holes and clipping |
| Buildings | Construction, production, owner flag, status marker, repair, damage and destruction | Stage, marker lifetime, blink period and occlusion |
| Selection and placement | Friendly and hostile selection, deselection, hidden marker, valid and invalid footprints, mouse and relative navigation | Shape, world cell, palette, visibility, deferred image timing and return to ordinary cursor |
| HUD | Credit changes and warning pulse, portraits, health bars, secondary panel and restriction indication | Source image, text or bar revision, visibility and placement at each UI scale |
| Radar | Off, activation, power loss, reactivation, row updates, pan and full map fit | Quadrant reflections, image timing, outline bounds, visibility and hover pointer |
| Scene changes | Entry, modal opening and return, restore, reload, flag ceremony and battlefield fade | Published identity, camera, palette, frozen versus advancing layers and replacement boundary |

Run the matrix with full and centered regions, all four extra margins, partial pieces, overlapping high and low priorities and a deliberately missing source tile. Include nearest sampling at integral scales for exact comparisons. Check fractional fit, linear sampling and each effect against their own output contract. Preserve the [world source grid](../../src/bin/host/renderer/filter.rs#L66) when a filter needs it. Verify HUD independence in Extended and whole-picture filtering in Classic.

## 07 — Optimize measured costs

First measure the corrected renderer with identical builds, hardware, view area, workload and refresh settings. Separate idle redraws, scrolling, dense combat, HUD-only changes, palette fades, map fit and repeated resizing. Count HUD and pointer work separately so the old world-only quad count remains interpretable.

| Candidate | Change to evaluate | Evidence required |
| --- | --- | --- |
| [Terrain pass](../../src/bin/host/renderer/land.rs) | Reuse world-space tile batches, update dirty cells and exposed strips, and use a full rebuild for large changes. | Count cells visited, lookups and submissions. Compare every incremental output with a forced rebuild, including cleared holes. |
| [Battle layers](../../src/bin/host/renderer/battle.rs) | Track actual layer changes separately from scene identity. Preserve order for overlapping sprites. | HUD-only changes leave world targets untouched in Extended. A fade reuses index layers. Idle draws cause no scene uploads or world rebuilds. |
| [Frame publication](../../src/presentation/live/frames.rs) | Reuse scratch storage, share immutable image revisions and avoid repeated piece scans or unconditional list copies. | Measure allocations, copied bytes and preparation time. Pin an older scene across later writes and check it again. |
| [Radar images](../../src/presentation/live/images.rs) | Reuse accepted row and quadrant updates instead of constructing redundant graphics during preparation. | Measure regenerated rows and uploads. Preserve partial writes, power animation and visibility changes. |
| [Atlas and targets](../../src/bin/host/renderer/device.rs) | Reuse handles for stable revisions. Track all live surfaces, atlas pages and peak overlap during resize or recovery. | No eviction of referenced slots, stale generation or unbounded growth. Check total bytes and device limits before allocation. |
| [Sampling and effects](../../src/bin/host/renderer/filter.rs) | Reuse programs across dimensions where profiling justifies it. Bound intermediate targets and avoid repeated failed allocations. | Count compilations and reallocations. Verify effect output, sampling, bypass and recovery at each size. |

Keep an optimization only when repeated measurements show a benefit for its target workload with no unexplained regression elsewhere. Record a decision to keep the simpler implementation when savings are inconclusive. Preserve zero full-frame CPU uploads and zero readbacks in ordinary native play. GPU readback belongs only to the audit.

## 08 — Qualification and rollback

Use the [audit commands and timing protocol](../render-audit.md) on desktop and WASM after extending the harness. Run the semantic replay and public provenance checks from the repository root.

```sh
cargo test --locked -p openburseg --lib scheduler::replay_tests
cargo test --locked -p openburseg --lib presentation::live::
cargo test --locked --features graphical,test-support --example render_audit
cargo run --locked --release --features graphical,test-support --example render_audit
python3 -B tools/provenance.py public
```

Exercise 320 × 224, smaller windows, 960 × 672, 1920 × 1080, portrait, ultrawide and HiDPI. Include both zoom endpoints, intermediate fractional scales, minimum and maximum HUD size and repeated switches. Inject unsupported dimensions, allocation failure, shader failure and context loss. Exercise retained recovery without depending solely on fault injection.

Report revision, build flags, actual renderer, device or browser backend, view size, world coverage, effect, comparison totals and missing cases. Measure at least three warmed runs per workload. Include preparation and submission time, p50/p95/p99 interval, allocations, upload bytes, quads by layer and peak live memory. Identify vsync limits and unavailable GPU timings. Keep emulated browser results separate from physical hardware.

**Completion requires** zero unexplained pixel differences at aligned samples, zero state or timing mismatches, no obsolete cursor dependency, no boundary-dependent terrain change and unchanged semantic replay. Record unsupported or untested configurations explicitly. A successful Classic run cannot qualify Extended.

**Rollback.** Keep each block reversible. Disable an optimization by forcing a complete redraw from the same publication. Bypass a failed effect first, then recover in Software Classic if needed. For a semantic regression revert the affected implementation and its expectation changes together, retaining the reproducer. Keep the updated software reference available throughout migration. Never restore retired assets from Git or silently require users to regenerate packs.
