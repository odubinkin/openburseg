# Refactoring 08 — Safe Rust at platform boundaries

**Status** — Proposed work. The inventory is a source review at
`366303664457114e9557520c51ec5f24f8b32fb3` on `network`, after
[Refactoring 07](refactoring-07-results.md). No migration or runtime
qualification is claimed here.

## Contract

Remove hand-written unsafe operations wherever a safe API preserves behavior.
Keep simulation, RNG consumption, tick order, presentation, input, audio,
saves, pack format, network protocol, replay compatibility and packaging
unchanged. Preserve failure paths and resource limits too. A behavior change
blocks the stage even if it eliminates the last unsafe block.

Keep `#![forbid(unsafe_code)]` in the [engine](../../src/lib.rs) and
[extractor library](../../extractor/src/lib.rs). Aim for the same guarantee
in the graphical client. Keep any indispensable platform code behind a
private safe interface. Count it even if moved into another crate.
Do not set an arbitrary maximum that rewards merging unrelated unsafe blocks.

## Reproducible inventory

From the repository root, record the revision and working tree before counting.
Repeat on the candidate, including new files before committing.

```sh
git rev-parse HEAD
git status --short --untracked-files=all
git grep -nE '(^|[^[:alnum:]_])unsafe([^[:alnum:]_]|$)|unsafe_code|no_mangle|export_name|link_section' -- '*.rs'
rg -n 'unsafe|extern "(C|system)"|no_mangle|export_name|link_section|from_raw|transmute|UnsafeCell' -g '*.rs'
rg -c 'unsafe[[:space:]]*\{' -g '*.rs' src/bin examples
```

Review matches by target and test configuration. Inspect multiline syntax,
generated bindings, macro expansions and JS callers separately. The table
counts explicit production blocks in source across all targets, once per
site. A block can contain multiple operations. Line numbers refer to the
reviewed revision. Paths are relative to [src/bin](../../src/bin/).

| Source | First block | Blocks | Responsibility | Stage |
| --- | ---: | ---: | --- | --- |
| `host/windows_icon.rs` | 41 | 1 | Embedded PNG lifetime | 01 |
| `host/macos_pointer.rs` | 29 | 2 | AppKit pointer and window state | 02 |
| `audio_output/desktop/linux.rs` | 115 | 5 | ALSA stream and recovery | 03a |
| `audio_output/desktop/windows.rs` | 236 | 5 | waveOut slots and event | 03b |
| `audio_output/mod.rs` | 228 | 4 | macOS queue and callback | 03c |
| `host/settings.rs` | 293 | 2 | Browser fullscreen | 04a |
| `host/gamepad.rs` | 212 | 1 | Browser controller state | 04a |
| `host/mod.rs` | 820 | 1 | Browser exit | 04a |
| `host/saves/web.rs` | 22 | 4 | Time and browser storage | 04b |
| `web_pack/mod.rs` | 38 | 5 | Pack selection and transfer | 04b |
| `multiplayer/playback.rs` | 78 | 3 | Replay picker | 04b |
| `multiplayer/browser.rs` | 54 | 7 | WebSocket and replay download | 04c |
| `audio_output/web.rs` | 97 | 4 | Web Audio lifecycle | 04d |
| `host/renderer/device.rs` | 131 | 1 | GL texture limit | 05 |

**45 blocks in 14 files** — 27 browser, 14 native audio, three native
window and icon, one graphics query shared across targets.

Track the following separately to avoid understating the boundary.

- AppKit also has an unsafe helper, three unsafe function pointer types
  and three message dispatch casts. Its helper performs operations outside
  explicit blocks. Inspect the body when enabling `unsafe_op_in_unsafe_fn`.
- The macOS audio test at line 526 and the Windows
  [driver double](../../src/bin/audio_output/desktop/waveout_test.rs)
  add two blocks. The double also declares 11 unsafe functions.
- [Allocation accounting](../../examples/render_audit/allocations.rs)
  adds three blocks, three unsafe methods and an unsafe trait implementation.
  [GL qualification](../../examples/render_audit/qualification.rs) adds four blocks.
- Four client `no_mangle` exports cover browser audio, network and pack
  integration. Review three more in the network guest example and four
  in campaign parity tools, including conditional attributes. Moving imports
  alone cannot make the client pass a blanket unsafe-code prohibition.
- The path rejection fixture in `src/assets/bundle.rs` is a string match.
  This inventory makes no safety claim about dependencies or generated code.

## Data rules for every stage

Follow [the repository's provenance rules](../../LEGAL.md#source-provenance).
Keep all ROM fragments and extracted resources out of Git, including tiny
samples, copied tables, traces containing payloads, screenshots, audio,
converted or encoded forms, compressed files and generated source. Apply
this to docs, task records, logs, snapshots and examples as well as tests.
Never stage such files, even temporarily. Never attach them to CI reports.

1. Build fixtures in memory from authored values and fixed seeds. Document
   the generator and expected outcomes. Use simple geometric patterns,
   invented identifiers, tiny authored worlds, fake clocks and scripted
   devices. Derive expectations independently of candidate code.
2. Prefer existing encoders for valid synthetic records. Construct malformed
   lengths and truncations independently. Exercise large limits with fake
   size providers before allocating. Use real allocations only in isolated
   boundary tests. Never reduce a stock input into a committed fixture.
3. Run public checks with no local game inputs. If an end-to-end comparison
   requires stock resources, use only locally supplied inputs in ignored
   locations. Keep both builds' output under ignored `target/` paths.
   Compare locally, retain only case IDs, counts, pass/fail and aggregate
   timings in Git. Missing local evidence stays explicitly pending.
4. Review every changed path and staged hunk before committing. Inspect new
   files before staging by name. Run [the public scanner](../../tools/provenance.py)
   both before and after staging. Its source scope excludes some paths
   including docs. Manual review covers the entire change. Stop on an
   unexplained binary, literal or include. Never loosen the scanner to pass.

## Delivery sequence

Stage 00 precedes all replacements. Stages 01, 02, 03, 04 and 05 can be
qualified independently against that baseline. Within a track, land one
substage at a time. Stage 06 follows all tracks. Use a separate reversible
commit and the per-stage gate for each accepted change. Keep experiments
local until they qualify. No backend or dependency is preselected.

### 00 — Capture behavior and enforce the starting boundary

Pin the full pre-implementation SHA, toolchain, lockfile, target, features,
profile and test inputs. If the source changed, reconcile the inventory
before editing. Run each deterministic comparison twice on the reference.
Investigate unstable results before using them as expectations.

- Record ordered commands, per-tick state and RNG, save bytes, replay events,
  wire messages and draw decisions for a seeded synthetic campaign and a
  two-seat session. Include save/resume, reconnect and a bank switch.
- Add test-only observers at existing seams. Show that enabling observers
  leaves results identical. Use [the parity runners](../../tools/campaign_parity/README.md)
  for their existing comparisons. They have historical references. Also
  compare the pinned pre-08 build directly with the candidate using the
  same driver. Never refresh expectations from the candidate.
- Record device format, buffer sizes, first sound, reset and shutdown times,
  underruns, callback allocations, frame times and peak memory on each
  target. Fix the workload, hardware and repetition count. Establish
  acceptable timing variation from repeated reference runs before evaluating
  replacements. Require exact equality for deterministic outputs.
- Start with a report of unsafe sites and reject new unreviewed sites.
  Require each exception to name the owner, contract, lifetime, threading,
  failure path, proof test and reason a safe alternative failed.

Exit when the reference runs agree and a deliberately altered synthetic
event is detected by the comparator. Remove the deliberate change.

### 01 — Windows icon

Preserve the executable ICO and the window PNG lookup order in
[app_icon.rs](../../src/bin/host/app_icon.rs). Try a safe resource reader
for the current executable's RCDATA ID 2. Decode while the resource owner
is alive. Avoid manufacturing a static slice. Keep the existing packaged
and source fallback paths. The public scanner rejects Rust file includes,
so a direct `include_bytes!` replacement would fail the gate.

Use generated valid and corrupt PNGs, missing and empty resources, and
different fallback files to establish precedence. Compare all decoded icon
sizes. Check the packaged executable on Windows with no sidecar. Preserve
the original [build configuration](../../build.rs) unless equivalent
resource lookup and shell behavior have been demonstrated.

### 02 — macOS pointer and fullscreen

Replace manual Objective-C dispatch in
[macos_pointer.rs](../../src/bin/host/macos_pointer.rs) with a safe window
API if it reports the same live AppKit state. Otherwise evaluate typed
AppKit bindings. Confine any raw view conversion to a main-thread adapter
with a documented lifetime. Never cache a detached window.

Inject window snapshots for corner positions, fractional coordinates,
outside-window movement, detached views and fullscreen transitions.
Preserve the top-left conversion, detached sentinel and unknown mode.
Compare real pointer motion, dragging outside the window, resizing, focus
loss and asynchronous fullscreen on standard and Retina displays. Reject
a replacement that substitutes the last input event for live coordinates.

### 03 — Native audio

Keep the mixer, command order, sample rate, channel order, conversion and
bank-switch barrier. Use [Device](../../src/bin/audio_output/desktop/mod.rs)
for the current push path. For callbacks, own the engine in the stream
closure and borrow only the supplied sample slice. Prototype a safe
platform wrapper or a shared backend such as CPAL behind these seams.
Reject any option that silently resamples, alters buffering or changes
device selection. A single implementation across platforms is optional.

Drive both versions with a synthetic silent bank, an authored impulse,
distinct left/right ramps, clipping limits and timestamped commands.
Compare PCM sample for sample at the same pre-device boundary on each
platform. Test disconnected senders, failure reporting, reset during
playback, repeated open/stop and stop before changing banks. Verify no
late writes, new callback allocations, blocking waits in callbacks or
additional underruns. Keep driver errors reproducible with scripted doubles.

| Step | Replacement and specific acceptance cases |
| --- | --- |
| 03a Linux | Wrap ALSA PCM ownership and slice writes. Preserve 480-frame stereo blocks, partial offsets, zero writes, interrupted waits, retry, underrun and suspend recovery. Stop during a retry without hanging. |
| 03b Windows | Replace manual header and sample ownership with a safe stream or owned slots returned only after completion. Preserve priming, restart, ring wrap, still-playing waits, timeout, reset and close order. Inject failure after each acquisition. Never free driver-owned storage on failed teardown. |
| 03c macOS | Replace raw callback state and buffer reconstruction. Preserve initial silence, fill size, pending command limit, panic containment, silence on failure and synchronous disposal. Simulate failed disposal and prove state outlives the last possible callback. |

Replace the raw macOS test access with a separately owned test state.
Keep the Windows ABI double until the safe double covers the same failure
sequences. Require real playback and teardown on each affected OS.

### 04 — Browser integration

First preserve the existing loader, plugin names, imports, exports and
version probes. Put foreign calls behind typed operations taking slices
or returning owned data. Move UI and policy decisions out of the bridge.
A safe Rust wrapper still depends on correct JS bounds checks. Evaluate
generated bindings only in an isolated build that passes the existing
loader, distribution and browser checks without changing public behavior.

For every transfer, validate the declared length before allocation and the
actual destination capacity **in JS before writing**. Copy synchronously
without retaining a pointer, crossing an await or re-entering Rust during
the borrow. Refresh views after memory growth. Test with guard bytes around
synthetic destinations and a mock that changes length between calls.
Check zero, exact fit, one over, invalid status and cancellation per API.

- **04a Window, gamepad and exit.** Wrap scalar imports. Preserve unknown
  fullscreen state, asynchronous confirmation, held and released buttons,
  disconnect, missing controller and exit behavior. Replay a scripted
  input sequence and compare actions frame by frame.
- **04b Storage, pack and replay.** Check [storage and pack JS](../../web/pack-picker.js)
  and [replay JS](../../web/network.js) together with Rust. Preserve timestamp
  IDs, ID enumeration, no overwrite, storage failure, pack retry and picker
  cancellation. Exercise the save limit from the source, 32 MiB pack and
  256 MiB replay bounds. Reject truncated or mismatched copies before
  decoding. Test a valid authored record round trip and invalid headers.
- **04c Multiplayer.** Retain socket generation ownership, invitation order,
  join acknowledgement, resume request, queue limits, 128-read pump cap
  and error mapping. Script stale close, disconnect, reconnect, oversized
  message, empty queue and send failure. Compare ordered wire bytes,
  replay download contents and resulting seat state with the reference.
- **04d Audio.** Pair [Rust](../../src/bin/audio_output/web.rs) with
  [the JS consumer](../../web/audio.js). Preserve readiness, user activation,
  stream exclusivity, reset and close. Test zero, maximum and excess frame
  requests, missing stream, memory growth and repeated starts. Verify the
  consumer copies stereo samples before another render or teardown.
  Compare synthetic PCM and ensure no stale playback after reset.

Run both mock bridge tests and the built application in a browser.
Verify the served directory contains no local pack or captured data.

### 05 — Renderer and diagnostic tools

Preserve [the cached device query](../../src/bin/host/renderer/device.rs),
the 4096 cap, non-GL fallback and texture budget decisions. Prefer a safe
capability query only if it agrees on real devices. Otherwise retain one
documented draw-thread adapter after context initialization. Never assume
all GL devices support the cap.

Inject small, equal and larger device limits, zero, exact budget and
one-pixel overflow. Compare reservation release, fallback decisions and
rendered synthetic patterns on the same backend. Qualify browser and native
contexts. Keep renderer string and subpixel probes out of production.
Preserve allocation counts and realloc semantics in the audit example.
Keep an isolated allocator implementation if safe instrumentation changes
what it measures. Report its exceptions separately.

### 06 — Compiler enforcement and final qualification

Enable `deny(unsafe_op_in_unsafe_fn)` and require documented unsafe blocks
in every affected target. Apply `forbid(unsafe_code)` to fully safe crates.
Where exceptions remain, use crate-level `deny(unsafe_code)` with narrowly
reviewed module exceptions, or a dedicated internal adapter crate.
Check exported symbols and target-specific entry macros before tightening
the client lint. Never silence a whole target or remove a diagnostic test
to reach zero. Verify the guard rejects a temporary synthetic violation.

Repeat the complete matrix from a clean build. Publish aggregate results
per target with reference and candidate SHAs, test counts, measured deltas,
remaining sites and dependencies introduced. Distinguish removed calls,
isolated calls and operations delegated to dependencies. Review lockfile,
licenses and [notices](../../THIRD_PARTY_NOTICES.md) for every dependency change.

## Per-stage gate and rollback

Run the common checks from the root with cached dependencies. Separate
locally dependent cases from public tests. Record exact commands, selected
test counts and any missing prerequisites.

```sh
export CARGO_NET_OFFLINE=true
python3 -B tools/provenance.py public
cargo test --locked --workspace
cargo test --locked -p openburseg --features graphical --bin openburseg
cargo check --locked -p openburseg --features graphical --bin openburseg
cargo check --locked -p openburseg --features graphical --bin openburseg --target wasm32-unknown-unknown
cargo check --locked -p openburseg --features graphical,test-support --example render_audit
git diff --check
git diff --cached --check
git status --short --untracked-files=all
```

Run native checks on each affected OS. Run the WASM check and browser
scenarios for shared or web changes. At stages 00 and 06 include all three
desktop systems and the browser, packaged builds, campaign and seat
comparisons, and the local-only cases described above. A cross-build cannot
qualify a real device. Record unavailable targets, zero selected tests and
skipped comparisons as pending. Never claim parity for an untested path.

Accept a stage only with zero deterministic differences, timing within
the predeclared reference envelope, no unexplained resource growth,
complete provenance review and an accounted-for unsafe inventory.
On failure, stop dependent stages, record the first divergent synthetic
case and restore the previous passing implementation, bindings and lockfile
together. Re-run the same gate. Preserve independent tests that still pass
against the reference. If no safe replacement qualifies, retain the smallest
reviewed adapter and document its outstanding contract and follow-up.
