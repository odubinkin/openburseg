# Refactoring 05 — Responsive zoom and GPU effects in Extended

**Implementation specification.** Baseline `graphics-refactoring` at `269c3dd`. Build on [Refactoring 04](refactoring-04.md) and its [qualification results](../render-audit.md). The changes below are proposed. The wheel fix can ship independently of the graphics changes.

The player should see the map recede as the wheel turns, with the same responsiveness as zooming in. The selected unit or building, its portrait and its status bars should share the chosen visual treatment. The HUD must keep its own size as the world zooms. CRT and scanlines should stay fixed on the display.

## Starting point and boundaries

| Already delivered | Preserve and extend |
| --- | --- |
| One published battlefield through play, transitions, restore and ceremony | Keep the published camera, terrain, accepted sprite list, palette step and generation together. Reproject complete observations between ticks. |
| Ordered indexed layers, retained terrain batches and culling | Continue resolving priority before palette lookup. A HUD change alone leaves the world targets and color resolve untouched. |
| Shared radar image revisions and procedural outline | Preserve partial updates, power animation, relocation, inverse picking and the white pointer over clickable radar. |
| Reusable effect program with a `SourceSize` uniform | Measure target churn separately. The recorded warm resize run already eliminated repeat compilation but still allocated 144 surfaces in 36 refreshes. |
| Shared backing reservations and fault recovery | Include every new surface, atlas page, palette and replacement overlap in the existing 128 MiB budget. Respect the smaller of the device limit and 4096 pixels per side. |
| Desktop pause preferences in `settings.ini` | Preserve existing files, defaults, independent UI scale and the session-only world zoom. Keep browser settings usable without filesystem access. |

Supersede the world-only Extended effect rule in Refactoring 04. Keep Software Classic as the independent reference and recovery path. Preserve Macroquad Classic's fixed 320 × 224 composition and existing single-effect results, authored screens, scripts, logical camera, simulation cadence, audio, random state, mission outcomes and save format.

Follow the [distribution rules](../../LEGAL.md). Use independently authored fixtures in Git. Compare optional local packs only in memory. Keep game data, captures, derived expectations, pixel dumps and traces out of commits and reports. Report aggregate counts and the first failing observation, role and coordinate. Allow test readback only outside timed runs.

## Delivery sequence

| Block | Requires | Reviewable result |
| --- | --- | --- |
| 01 | Baseline | Reproducer separates delayed coverage from slow rendering |
| 02 | 01 | Wheel zoom progresses during continuous input and reverses immediately when covered |
| 03 | 02 | Independent checks of the final Extended picture and layer costs |
| 04 | 03 | Filtered transparent HUD groups with bounded GPU storage |
| 05 | 04 | Stable screen effects and compatible graphics controls |
| 06 | 02–05 | Measured world filtering and allocation improvements |
| 07 | 01–06 | Desktop and browser qualification with rollback evidence |

## 01 — Reproduce the outward wheel jump

**Reported symptom.** Zooming out with the mouse wheel lags and then jumps. Zooming in feels normal. Establish the cause with the actual host decision path before choosing a performance fix.

[Gameplay](../../src/bin/host/gameplay.rs) requests a projection each refresh. On a normal 20 ms gameplay tick it publishes earlier geometry before preparing the next list. [MissionFrames](../../src/presentation/live/frames.rs) captures the union of the logical viewport and the requested view at the prepared camera. [Scene::supports](../../src/presentation/live/frames/scene.rs) requires both region and coverage. [complete_observation](../../src/bin/host/renderer/mod.rs) retains the previous scene and view when the newest request exceeds that coverage.

A narrower view often fits immediately. During repeated outward steps a valid wider publication can still be narrower than the **latest** request. The renderer can reject consecutive intermediate views until input stops. This is a testable explanation for the asymmetry. Reallocation, input quantization and time spent capturing additional terrain may contribute independently.

1. Drive the production wheel accumulator, projection, prepare/publish order and presentation choice with deterministic deltas. Start at 100% on a stationary, centered full map. Schedule one observation per refresh for the first regression. Repeat with zero, one and several ticks per refresh. Keep the host decision logic accessible to tests without duplicating it in the harness.
2. Reproduce the sequence below with exact requested coverage and no lookahead. Check the first newly covered step even while a newer request is pending. Repeat in reverse and under real 60 and 120 Hz refresh schedules with 50 Hz observations.
3. Record input, accumulated remainder, requested scale, prepared and published bounds, displayed scale, camera, observation ID and reason for each hold. Measure refreshes and elapsed time to first motion, longest stationary interval during input, largest visible step, time to settle and direction reversals. Count skipped usable publications separately from missing coverage.
4. Compare Nearest with effects off against Linear, Sharpen and Scale3x. Measure preparation, target allocation, shader compilation, filtering, submission and frame intervals separately. The existing [resize workload](../../examples/render_audit/workloads.rs) starts with wide coverage. Add a growing capture workload that exercises the real publication delay.

| Refresh | Target | Widest published step | Current hold rule | Required progress with this coverage |
| --- | ---: | ---: | ---: | ---: |
| Initial | 100% | 100% | 100% | 100% |
| First outward step | 96% | 100% | 100% | 100% |
| Second outward step | 92% | 96% | 100% | 96% |
| Third outward step | 88% | 92% | 100% | 92% |
| Wheel released | 88% | 88% | 88% | 88% |

This table predicts a controlled fixture. Record observed results separately. Verify a physical wheel on desktop and browser wheel events alongside injected deltas. An average frame rate alone cannot detect a held image.

## 02 — Present the best complete zoom step

Separate the player's target from the projection that can be drawn now. Preserve fractional accumulation, direction reset, the four percentage point limit per accepted coarse input, keyboard controls, center anchor and exact map-fit and Classic-fit endpoints. Keep UI scale independent.

1. Continue requesting the latest target for preparation. Associate each publication with enough projection information to reconstruct its covered step. Recompute against its own camera, current region and compatible window geometry. Never infer an exact zoom solely from rounded capture bounds.
2. Present the target immediately if covered. Otherwise advance toward it using the widest supported intermediate step between the displayed scale and the target. Validate the whole rectangle with `Scene::supports`. Continue displaying current world motion at the last scale when a newer compatible publication covers it. Hold the previous complete pair only when no safe replacement exists.
3. Coalesce superseded requests. On reversal discard stale outward intent immediately. A covered inward request still appears on the same refresh. Avoid a queue that keeps zooming after release. Keep the existing resize hold for incompatible geometry and clear pending state across restore, region change, Classic selection and backend recovery.
4. If the first step still stalls or multiple steps accumulate between publications, measure a bounded extra capture for the next outward step. Clip to playable bounds and cover terrain and sprites together. Use the existing terrain culling and measure preparation and memory near map fit. Avoid permanent full-map capture. If needed, bound visible catch-up within available coverage without delaying normal inward input.
5. Use the displayed pair for [pointer inversion](../../src/bin/host/pointer.rs), placement, edge scrolling, selection, radar outline and radar clicks. Latch clicks once against what the user saw. Never advance a tick for zoom, expose blank margins, stretch missing terrain or mix publications.

**Release gate.** In the fixture above, show 96% and 92% while the wheel is moving and 88% as soon as it is covered. Require zero skipped usable publications. For a longer monotonic stream, require progress on each refresh that gains usable coverage, no wrong-way steps and convergence on the first refresh covering the final request. With one input per observation and steady delivery, no displayed jump exceeds one accepted step. At higher input rates report coalesced steps, first-motion latency and worst hold against both the baseline and mirrored inward stream. For each covered request require zero extra refreshes of presentation delay. For an initially uncovered step report publication wait separately. A persistent freeze followed by a release jump fails.

Exercise fractional trackpad input, coarse wheel events, rapid reversal, held endpoints, keys, simultaneous pan, map edges, shake, pause, resize, DPI changes, restore and clicks during pending coverage on both regions. Include a test where a genuinely unsupported resize still holds. Run the existing parity and transition checks before shipping this block.

## 03 — Verify the composed image

[Battle::collect and overlay](../../src/bin/host/renderer/battle.rs) separate every Extended UI role except selection. The host filters the resolved world before drawing those roles. The [current effect loop](../../examples/render_audit.rs) checks the world separately from the HUD. Extend the audit to render the actual final composition into a test target and compare it with independently sampled expected pixels.

- Cover primary and secondary portraits, health and secondary bars, restricted status, credits, blinking notices, radar imagery, its outline, the world selection marker and the cursor. Use both unit and building selections. Assert the expected role is visible before sampling it.
- Use synthetic patterns with known corners, repeated colors, one-pixel strokes, transparent holes, flipped tiles and cross-tile edges. Exercise light and dark moving backgrounds. Compare actual bytes with [independent kernel expectations](../../examples/render_audit/effects.rs). A uniform patch may legitimately stay unchanged.
- Inject a bypassed bar, opaque transparent pixel, stale portrait, displaced stripe and double-applied fade. Require a failure at the correct layer and coordinate. Retain exact aligned checks and the documented fractional sample rules.
- Extend [device counters](../../src/bin/host/renderer/device.rs) with group rebuilds, filtered pixels, composition draws, cache hits and misses. Distinguish a change to the HUD from a change to world color. A zero world draw count can accompany a new HUD publication.

## 04 — Process the HUD on the GPU

Keep the indexed atlas at Nearest. Its texels carry palette indices and its gutters repeat tile edges. A neighborhood filter needs the colors of adjacent pixels in the assembled image, including pixels across tile seams.

| Producer | Working grid | Presentation |
| --- | --- | --- |
| Terrain, sprites, selection and placement | Existing priority resolve, then world colors | World projection and zoom |
| Portraits, bars and status | Compact transparent group at original UI resolution | Upper right at UI scale |
| Credits and notices | Independent bounds for frequently changing or separately anchored content | Existing right and center anchors |
| Radar imagery | Published 64 × 64 image | Current adaptive radar position |
| Radar outline and pointer | Procedural outline in drawable coordinates, then the existing pointer | Preserve geometric thickness, picking and hotspot |

1. Derive group bounds from accepted pieces. Preserve order, flips, offsets, clipping and overlap, including hidden pieces and empty groups. Split groups if batching would reorder overlapping content. Apply [HUD placement](../../src/presentation/live/view.rs) at composition time. Keep the outline above the radar image and the pointer last.
2. Resolve the palette and published fade once into cleared RGBA targets. Extend the [opaque filter](../../src/bin/host/renderer/filter.rs) with an explicit alpha contract. Normalize fully transparent samples to zero. For Scale2x/3x compare complete samples and copy the selected alpha. For Smooth and Sharpen preserve center coverage and substitute the center for transparent neighbors. Use premultiplied colors for Linear and matching source-over blending. Test holes, edges and padding for halos.
3. Apply Scale2x, Scale3x, Smooth or Sharpen on each assembled group at its own pixel grid. Sample the result with Nearest or Linear at the requested UI scale. Keep the direct overlay for Nearest with pixel filtering off where equivalent. Avoid a full-window transparent HUD surface.
4. Cache by generation, ordered visible content, source revisions, palette step and effective filter. Separate source, filtered output and placement invalidation. Changing zoom or UI scale alone repositions reusable HUD content. A camera move updates the outline independently of radar pixels. Credits, damage and selection invalidate only affected groups. Release stale resources on replacement and recovery.
5. Submit geometry, accepted atlas updates, palette changes and uniforms from the CPU. Keep color processing, scaling, blending and composition on the GPU. Ordinary Macroquad play requires zero framebuffer readbacks and zero complete CPU frame uploads. Software Classic remains available for recovery.

**Acceptance.** Compare cached and forced redraws across both maps, every fade step, selection changes, disappearing bars, radar power transitions and all UI scale limits. A HUD-only change causes zero world layer rebuilds and zero world filter reruns. An idle redraw rebuilds no groups. Check the original unfiltered path byte for byte.

## 05 — Separate pixel filters from display effects

Use one screen-space pattern for the whole Extended picture. Anchor scanline parity and the CRT channel cycle to the top-left drawable pixel. Account for GL row direction, viewport offsets and DPI. Preserve the current attenuation factors. Scrolling, zooming, radar relocation and UI resizing must leave the pattern stationary at a fixed drawable coordinate.

Apply the mask once after the world, HUD and outline, before the game cursor or system pointer. First test a multiplicative fullscreen draw without an intermediate color copy. Compare it with a reference that processes the composed image, including rounding and translucent edges. A shared final-output shader per layer is acceptable only with equivalent blending. Keep a bounded composite target if the device requires one. Never read back for composition.

**Proposed Extended controls.** Keep Sampling and UI Scale. Split Effect into Pixel Filter (Off, Scale2x, Scale3x, Sharpen, Smooth) and Display Effect (Off, Scanlines, CRT). Apply pixel filtering to the HUD by default. Support combinations such as Scale3x with CRT. Keep the Classic and authored-screen single-effect behavior explicit when switching modes.

- In the [pause menu](../../src/pause/graphics.rs), verify row placement, keyboard and pointer navigation, reset, warnings and recovery. Preserve the existing single-effect choice for Classic and fixed screens. Keep the Extended pair when switching away and back.
- In [desktop settings](../../src/bin/host/settings.rs), read legacy `graphics_effect` by name. Map a pixel filter to that filter with display effects off, CRT or Scanlines to that display effect with pixel filtering off, and Off to both off. Seed the legacy single choice unchanged. Prefer valid explicit Extended values when present. Test missing, unknown and mixed keys, reset, restart and session-only browser use. Preserve unrelated preferences.
- Test every combination at both sampling modes. Require a continuous pattern across the world, right panel and radar. Include transitions to fixed screens and back. Document the scope of each setting in the user controls and audit when the implementation ships.

## 06 — Reduce measured GPU work while zooming

Compare the current capped intermediate output with direct evaluation of Scale2x/3x at destination pixel centers for Nearest. At map fit a 960 × 672 window can display a 1984 × 1389 world source. The existing cap can still produce a 4096 × 2867 intermediate, about 44.8 MiB for that surface alone. Measure actual time and allocation size on each device.

- Derive the source neighborhood and subpixel choice from the same transform used for presentation. Compare direct output with a software reference for the intended grid. Record differences between the existing capped grid and ideal integer enlargement explicitly. Retain the intermediate for Linear until interpolation of the filtered result is independently verified.
- Measure repeated outward and inward sweeps separately from idle reuse. Compare direct evaluation on moving frames against reuse of cached output on unchanged frames. Preserve source detail, border clamping and the fast unfiltered path.
- If allocations remain expensive, test bounded surface reuse with an explicit active rectangle. Clamp samples to that rectangle and check its edges after shrinking and growing. Include replacement overlap in the shared reservation. Keep the simpler path when savings are inconclusive.
- Retain an optimization only with repeatable benefit on the target workload, no unexplained image differences, no new compile per size change and no regression in the zoom gate. Report losses as well as gains.

## 07 — Qualification and rollback

Run the [desktop and WASM audit protocol](../render-audit.md) and the following checks from the repository root. Add the new cases to the ordinary audit and workload driver so qualification exercises the shipping path.

```sh
cargo test --locked --features graphical,test-support
cargo test --locked --features graphical,test-support --example render_audit
cargo run --locked --release --features graphical,test-support --example render_audit
cargo run --locked --release --features graphical,test-support --example render_audit -- --profile-workloads
python3 -B tools/provenance.py public
git diff --check
```

Repeat the [window matrix](../../examples/render_audit/qualification.rs) on both regions, including small, portrait, ultrawide and HiDPI windows. Cover 50%, 100%, 115% and 150% UI, both zoom endpoints and intermediate fractional scales. Cross the point where the radar changes corners. Verify entry, pause, production, restore, ceremony and final fade. Preserve the paired histories, semantic replay and full rebuild comparisons from Refactoring 04.

Record revision, build flags, actual device, renderer and browser backend. Compare at least three warmed runs with identical input and window sizes. Report latency and step metrics from block 01, p50/p95/p99 frame intervals, preparation and submission time, per-layer work, transfers, allocations, shader compilations and peak backing. Separate vsync, emulated browser results and unavailable GPU timings. Record manual wheel observations and untested hardware explicitly.

Inject shader, allocation, texture-limit and recoverable context failures during scrolling and fades. Bypass a failed optional stage with a visible warning, preserve the selected preference and avoid repeated failing allocations. Release optional targets before falling back to the direct HUD. If the native renderer fails, recover the same publication and fade step in Software Classic.

**Rollback.** Keep the wheel correction independently reversible. Retain the regression fixture even if lookahead is removed. Restore the existing capped world pass or direct HUD independently on a failed optimization. Preserve legacy preferences and tests for the reported symptoms. Close only after both zoom directions, final filtered HUD pixels, GPU transfer limits and recovery pass independently.
