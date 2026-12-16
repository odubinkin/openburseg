# Refactoring 01 — Mission cost, frame publication and platform limits

**Status** – proposed work based on static review of `24dd29b`. The review follows the Rust mission loop, presentation, resource loading and browser audio. No profiling, gameplay runs or external hardware research were performed. Priorities express what to investigate first. Timing improvements remain hypotheses.

Start with a reproducible long mission and one small change to team execution. The scheduler can copy a world that grows with the history of the mission, twice for a single team pass. This deserves measurement before investing in a new renderer. Keep the current behavior as the reference throughout.

## Cost and risk register

### P1 · Repeated snapshots of growing state

- [MissionSimulation::transaction and team_pass](../../src/world/scheduler/frame.rs#L168) copy the world and RNG before calling the team script. [World::run_team_script](../../src/world/teams.rs#L729) takes another trial copy and commits on success. This is a concrete nested path for automated teams. Counts depend on due work. The outer boundary also handles script result conversion, so simply deleting it risks partial commits.
- [World](../../src/world.rs#L291) owns vectors of units and buildings. [Field creation](../../src/world/transport/spawn.rs#L246) assigns the next vector index. [FieldAllocations::reserve and release](../../src/world/allocation.rs#L151) reuse seats and remove active IDs while keeping issued ranks. [Retained lookup](../../src/world/allocation.rs#L265) can intentionally resolve an old ID through the seat to a later occupant. Active population therefore understates the amount of state copied. This is retained history with observable semantics. Its actual memory slope needs measuring.
- **First change.** Extract a private script body that operates on the caller's trial world and RNG. Keep the standalone transactional wrapper, including its resume path. Call the body inside the scheduler transaction. Preserve the live script state exchange across callbacks. Test failure after a callback, successful return, interrupted execution and retry against the reference. Require one fewer full snapshot on this path and identical committed outputs.
- **Only if cost still grows materially.** Inventory readers of retired records and issued IDs, including scripts and queued events. Separate compact rank history from live payloads. Reclaim payloads only after proving all required reads can be reconstructed. Exercise release, vacancy, reuse and stale references in that order. Avoid renumbering IDs or introducing a generic stale-handle rejection rule. If equivalence is unclear, leave storage intact and investigate sharing immutable state first.

### P1 · Repainting an unchanged published picture

[Host gameplay](../../src/bin/host/gameplay.rs#L858) calls [MissionFrames::battlefield](../../src/presentation/live/frames.rs#L895). Seeding is conditional, but rasterization follows even with a retained publication. [SpriteFrameSnapshot::raster](../../src/presentation/live/frames.rs#L109) builds a fresh occupancy buffer. [present_live](../../src/bin/host/mod.rs#L432) updates the texture on each call. At [320 × 224](../../src/presentation/live.rs#L49), a full RGBA upload carries 286,720 bytes, or 34.41 MB/s at 120 calls/s. This is arithmetic for a hypothetical rate, excluding driver costs. [Terrain capture](../../src/presentation/live/terrain.rs#L601) already bounds its cell scan to the viewport.

1. Count observations, raster calls and uploads separately. Start with ordinary gameplay. Reuse cleared occupancy and priority scratch storage where ownership permits.
2. Give each completed visual publication a revision. Include image-only writes, palette, cursor, retained terrain and HUD changes. Key the uploaded picture by texture lifetime, screen and revision. Invalidate on screen switches and texture recreation. Bypass reuse for fades and modal transitions initially.
3. Draw the existing texture on unchanged repaints, including after resize. Keep input, simulation, observations and frame completion running. Verify one raster and upload for a static publication drawn ten times, then exactly one more after a visual change. Compare every resulting pixel against the uncached path.

### P2 · Expensive representation of queued graphics

[ImagePublication::stage](../../src/presentation/live/images.rs#L212) clones a tile chunk into a fresh Arc. Partial writes later use copy-on-write. [Frame preparation](../../src/presentation/live/frames.rs#L754) already shares some private graphics within a frame. Count cloned bytes by bank and distinguish deep copies from Arc handle copies. Use stable asset references or shared immutable chunks for complete replacements. Keep owned buffers for partial edits. Preserve write order and snapshot lifetime. A deferred radar quadrant or partial HUD update must leave unrelated bytes untouched. Avoid collapsing the entire queue into the last write.

### P2 · Host control flow and special cases

[Host::step_gameplay](../../src/bin/host/gameplay.rs#L14) mixes input edges, panel clocks, simulation, error handling, fades and drawing across roughly 900 lines. Starport checks against numeric kind 11 recur during [opening](../../src/bin/host/gameplay.rs#L740) and [drawing](../../src/bin/host/gameplay.rs#L783). A missing panel can trigger late initialization in the drawing path. This fallback obscures the transition responsible for constructing the panel.

Extract a typed panel classification and an explicit transition table for opening, active, closing and return. Record which panel is requested and which remains visible during a fade. Move modal initialization into transitions, instrument the fallback, and remove it only after recovery tests cover every caller. Keep pressed edges consumable once across multiple ticks. Preserve the difference between a halted mission with a drawable window and a fatal presentation error. Correct misleading local documentation along the way, such as the scheduler transaction's description of its callback as a formatter.

### P2 · Browser audio competes with frame work

[The web callback](../../web/audio.js#L39) enters the main WASM instance synchronously and deinterleaves samples on the same thread. [The Rust bridge](../../src/bin/audio_output/web.rs#L48) accepts exactly 1,024 frames and returns a null pointer for other sizes. Long frames can delay delivery. Measure callback gaps against 1,024 / sample rate seconds, unexpected sizes and silent blocks under heavy simulation and tab resume.

If gaps correlate with stalls, prototype a bounded PCM queue feeding an AudioWorklet. Handle variable consumer block sizes, prefill, underrun silence, reset and bank switching. Keep the current backend selectable during comparison. Account for queue latency and browser deployment requirements before adopting shared memory. Verify ordered commands and no old audio after reset. Leave native device handling alone.

### P3 · Startup and bounded list work

- [MemoryAssets::resource](../../src/assets.rs#L139) clones each requested byte vector. [GameAssets::load_from](../../src/assets.rs#L266) eagerly decodes all 27 scenarios. Measure startup peak and time to first frame separately from gameplay. Try borrowed memory slices with owned filesystem reads if copies dominate. Keep eager validation and malformed-resource diagnostics. Lazy loading changes failure timing and needs a separate decision.
- [DescriptorOrder::reconcile_bounded](../../src/presentation/live/projection.rs#L180) rebuilds a tree, scans membership linearly and inserts by swaps. Membership alone can be quadratic, but lists are small. Profile a full modal before adding an index. Preserve insertion history, ties and the order of survivors. A fresh global sort changes behavior.

## Which Mega Drive constraints still matter?

The [live compositor](../../src/presentation/live.rs#L1) already avoids device registers, DMA slots and hardware sprite allocation. The remaining limits occur at different stages. The host has no intrinsic need to discard an 81st piece, but removing a limit can change later observations. Keep the reference path as the default.

| Constraint and evidence | Decision and experiment |
| --- | --- |
| [80 emitted pieces, eight pressure bands](../../src/presentation/live/projection.rs#L12) and [previous observation state](../../src/presentation/live/projection.rs#L297) | Isolate as a display policy. First count lost pieces by reason. Try an opt-in higher output cap independently of pressure suppression. Compare 79/80/81 pieces, protected UI, hidden pulses and the next observation. Visiting additional descriptors can advance their pulse state. |
| [208 mission descriptors including 11 UI roles](../../src/world/map/effects.rs#L16), [32 modal descriptors](../../src/presentation/live/projection.rs#L17) | Separate logical admission from backing storage. [Mission admission](../../src/world/map/effects.rs#L99) happens before rendering. [A rejected effect](../../src/world/map/effects.rs#L437) can still update a shared image and live without a drawable. Raising the output cap cannot recover it. Trial extra modal visuals separately. Defer mission overflow until a shadow projection can leave logical admission, ordering and shared images unchanged. |
| [Shared image banks and deferred writes](../../src/presentation/live/images.rs#L259) | Physical transfers can use references and patches. Keep the time at which an image becomes visible, even when the geometry was prepared earlier. Do not model raw memory aliasing on exhaustion. |
| [Logical canvas](../../src/presentation/live.rs#L49) and [viewport passed to simulation](../../src/bin/host/mod.rs#L485) | Scale output and transform pointer coordinates independently. A wider logical viewport can affect scripts. Require a separate gameplay decision for wider visibility. |
| [20 ms clock with a 100 ms frame clamp](../../src/bin/frame_clock/mod.rs#L4) | Keep deterministic cadence. The clamp is a host overload policy. Measure discarded elapsed time after stalls. Avoid tying simulation or sprite observations to monitor refresh. |
| [First-free seats and production capacity](../../src/world/allocation.rs#L151), [menu rejection](../../src/world/control/input.rs#L139) | Preserve as rules. Capacity affects available commands and subsequent identities. Dynamic storage can replace an implementation detail without granting extra admissions. |

## Delivery order and acceptance

Each row is an independent review unit. Start from the same reference inputs. Revert a failed unit before stacking another optimization on it.

| Step | Depends on | Deliverable and exit condition |
| --- | --- | --- |
| 0 | Baseline commit | Deterministic replay fixtures and counters below. Two reference runs yield identical logical traces and frame hashes. |
| 1 | 0 | Remove the redundant team snapshot. Compare blocked and successful paths. Decide on storage work from long-run growth. |
| 2 | 0 | Reuse raster scratch, then cache unchanged uploads in separate commits. Check invalidation and pixel equality at each step. |
| 3 | 0 | Extract panel transitions under recovery tests. Compare edge consumption, clock resets, outgoing raster and halt behavior. |
| 4 | 0 and relevant measurements | Select storage, image sharing, audio or startup work by measured impact. Keep each change isolated. Drop experiments that add complexity without repeatable benefit. |
| 5 | 2 and 3 | Extract reference display limits first with zero differences. Gate each relaxed limit separately. Accept only reviewed visual differences in overflow cases and identical gameplay traces. Disable the option to roll back. |

### Measurement and regression protocol

Use release builds on native and WASM. Record revision, compiler, target, device, browser, refresh rate, scenario, seed and tick-indexed inputs. Keep local game data out of fixtures and commits. Warm up for 30 seconds and repeat each case five times. Compare medians and p95/p99 timings per target against interleaved baseline runs. Report run-to-run spread. Treat changes within baseline noise as inconclusive.

- **History cost** — compare early and late windows of a 30-minute scenario with repeated creation and release at similar active counts. Track issued IDs, live counts, retained records, heap, WASM memory high-water mark, world snapshots per tick and time in transactions. Distinguish reserved memory from live allocations.
- **Frame cost** — replay idle, scrolling and crowded views at 50, 60 and 120 presentations/s with the same logical inputs. Include fades, panel return, cursor-only updates, resize and a one-second stall. Record tick time against 20 ms, frame time against refresh interval, raster time, transferred bytes and callback gaps. Repeat timing without heavy tracing.
- **Correctness** — compare committed actor order, RNG, script state, pending events, input results and outcome per tick. Compare prepared and published geometry, bank contents and RGBA hashes per observation. On divergence save the first differing tick, phase and field. Stop on unexplained differences, missed input, new audio gaps or repeatable tail-latency regressions.

Run these existing suites during implementation. Add replay and performance instrumentation in step 0.

```sh
cargo test --locked --workspace
cargo test --locked -p openburseg --features graphical --bin openburseg
```

Start with [blocked retry and roster compaction](../../src/world/scheduler/tests.rs#L373), [descriptor admission](../../src/world/map/effects.rs#L828), [repaint idempotence and pressure](../../src/presentation/live/projection.rs#L734), [retained camera and graphics](../../src/presentation/live/frames/tests.rs#L368), [partial image writes](../../src/presentation/live/images.rs#L323) and [host recovery](../../src/bin/host/tests/frame_recovery.rs#L195). Browser timing and audio require an additional real-browser run.
