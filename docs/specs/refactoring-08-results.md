# Platform boundary qualification

Reference `afbce0639e93f81b203aacb69901cd2a5a38d365` on network, clean.
Only task records and the proposal changed since the source review. Rust
1.91.0 (f8297e351), aarch64-apple-darwin, wasm32-unknown-unknown,
Cargo.lock SHA-256 `1d635db80a6803999c3022464ad552c48e206e7f8ee8be08d3dd3d2c76095551`.
Use Cargo test/dev profiles with CARGO_NET_OFFLINE=true. Default features
for the authored replay and seat observers, graphical for client checks,
graphical,test-support for render_audit. Use only disposable traces under target.

## Reference protocol

- `python3 -B tools/campaign_parity/pre08.py` runs the authored campaign
  twice at the pinned revision and once on the checkout. Both input routes
  cover ticks 1–120, including state, events and pixels. Compare every file
  byte for byte, including scheduler visits, RNG, saves and observer control.
- `python3 -B tools/campaign_parity/seats.py --network-reference afbce0639e93f81b203aacb69901cd2a5a38d365 --repeat --two`
  uses houses 0 and 1, seed [2,2,2] and 20 ms ticks from the parity README.
  Record length-prefixed submit packets, deltas and snapshot payloads
  in order. Reinstall a snapshot at tick 75 and submit Stop at tick 76.
  Reject a changed receipt and an extra marker. The original three-seat
  fixture remains available by omitting the last option.
- `python3 -B tools/unsafe_inventory.py` compares explicit markers by file
  and source signature, including repeats, tests, conditional exports and
  the bundle rejection string. Review the output of `--report` when moving
  sites. This lexical check complements compiler checks and manual review
  of block bodies, generated code, macro expansions and JS.
- For each commit run `python3 -B tools/provenance.py public` before and
  after staging, then `git diff --check` and `git diff --cached --check`.

The original [inventory](refactoring-08.md) counts 45 production blocks,
two test blocks, seven audit blocks and eleven exports. Hardware checks
without repeatable reference measurements remain pending. No performance
envelope or real-device equivalence is inferred from synthetic checks.

## Local checks

In the commands below, client filters follow
`cargo test --locked -p openburseg --features graphical --bin openburseg`.
Baseline filters were `app_icon::` (2), `audio_output::` (7) and
`audioqueue_processes_silent_buffers_and_closes -- --ignored` (1 real
macOS device). The authored gradient encodes x, y and a constant tag in RGB.
For each output pixel the expected center is floor((2i+1) × 32 / side).
The desktop mock compares the initial silent block, 40 blocks per sequence,
reset and the bank stop barrier. The two-seat comparison passed twice on
the reference and against the checkout (151 states, 302 seat observations,
6 receipts), detecting both negative controls.

Baseline `node --test web/{fullscreen,gamepad,saves,network,audio}.test.cjs`
passed 13 cases across the five files. The offline debug build succeeded.
Unfiltered Cargo metadata required uncached getrandom 0.4.4. For local
packaging only, add `--filter-platform wasm32-unknown-unknown` to the
metadata command in `python3 -B tools/build_web.py --debug --output target/ref08/baseweb`.
Use a sparse 33554433-byte file and
`PLAYWRIGHT_BROWSERS_PATH="$PWD/target/web-smoke/browsers" node tools/smoke_web.cjs target/ref08/baseweb target/ref08/large.obsp`.
Chromium passed favicon, cancellation, oversize and malformed retry checks.
No local pack was served. At baseline, stock gameplay, full hardware timing and other
desktop devices remain pending.

## Stage evidence and exception ownership

The unsafe inventory changed from **45 to 28 production blocks**. The browser
dropped from 27 to 9. Eight reviewed unsafe extern declarations now encode
which imports are safe for all scalar inputs. This changes no JS ABI. Native
audio retains 14 blocks, the icon retains one and graphics retains one.
AppKit now has three explicit blocks because the former unsafe function
body is explicit. Its three typed dispatch casts remain. The separate test
count fell from two to one. Seven diagnostic blocks and eleven symbol
attributes remain. No dependency, lockfile, build script, distribution
format or license changed. No calls moved to a dependency.

| Stage and owner | Contract, fallback and reason for retention | Focused proof |
| --- | --- | --- |
| 01 app_icon | RCDATA 2 belongs to the executable. Decode synchronously on startup before trying package and checkout. No safe executable-resource reader in the current API. | `app_icon::` 3 |
| 02 macos_pointer | Fetch the attached window on each main-thread call. No retained view or window. Event coordinates cannot report live out-of-window motion. Detached returns (-1,-1) or unknown. | `-- macos_pointer fullscreen_startup` 2 |
| 03a desktop/linux | Worker owns nonblocking ALSA handle. Write only complete stereo frames from a borrowed slice. Bounded 40 ms waits, prepare on suspend or underrun, propagate errors and close. A replacement must preserve the default PCM parameters. | `playback::tests` 2 |
| 03b desktop/windows | Boxed slots own preparation flags and copy samples with Cell only after completion. Retain slots and event on failed shutdown. The event and header ABI still requires stable addresses. | `desktop::windows` 2, including nine failure points |
| 03c audio_output/platform | Host alone owns the reference count. Serial callback accesses only the stable payload and checked queue buffers. Preserve silence, panic containment and the 1024-command limit. Failed disposal intentionally retains a reference. A different stream cannot assume this queue's shutdown semantics. | `audio_output::` 11 plus one explicit device test |
| 04a host | Browser thread samples the plugin status and mask, with unknown mode and asynchronous confirmation. The existing loader requires named imports. | `node --test web/{fullscreen,gamepad,saves}.test.cjs` 5 |
| 04b web_transfer and saves | Check 8/32/256 MiB bounds before Rust allocation. JS checks the current view and length synchronously. Reject mismatch, preserve retry and cancellation. The pointer ABI is required for existing picker and storage plugins. | `-- web_transfer host::saves` 1 transfer test, `node --test web/{pack-picker,saves,network}.test.cjs` 4 |
| 04c multiplayer/browser | Synchronous packet and URL copies only. Private download copy precedes navigation. Generation, invitation, acknowledgement and 128-read cap stay in place. Reject invalid counts or send failure. | `node --test web/network.test.cjs` 3 |
| 04d audio_output/web | The browser thread copies interleaved stereo before the next render, reset or close. Reject invalid ranges, refresh views after growth. Version exports and stream pointer remain loader requirements. | `node --test web/audio.test.cjs` 6 |
| 05 renderer/device | Current draw thread owns the context. One cached integer query preserves small GL limits and the 4096 fallback. No equivalent safe capability was established. Audit-only GL strings are read immediately and the allocator forwards System semantics including failed realloc. | `cargo test --locked -p openburseg --features graphical,test-support --example render_audit texture_` 2 |

The waveOut double keeps the native signatures for injected failures. The
audit allocator and probes are restricted to the example. The network guest
and campaign probes keep their named exports for the JS harness. Production
code may not rely on these diagnostic exceptions. Follow-up on native systems
requires real Windows resource lookup without sidecars, Linux and Windows
device playback and teardown, and main-thread focus, drag and fullscreen
trials on both display densities. Keep existing adapters until safe replacements
can demonstrate the same live state, PCM buffering and failure paths.

## Final qualification

Candidate `ca3a1d323a0488616919adc8a60d70423a1f7aee`. The production
boundary changes end at `c95c8ae6267a7a302416983baf83b77cae3a8c51`.
The final follow-up changes only three startup test input sequences.
The campaign comparison covers 785 identical records plus replay and observer
visits. The paired session matched all 151 states and all wire bytes. Both
negative controls failed as expected. The legacy-save check distinguishes
the historical decoder from the pre-08 decoder which accepts legacy effects.

Use an initially empty `CARGO_TARGET_DIR="$PWD/target/ref08/clean"` for
the Cargo matrix below. All checks are offline. The initial workspace build
detected that Cargo auto-discovered web_transfer.rs as a binary. Moving the
module under web_pack removed that unintended target. The rerun passed.

| Command | Result |
| --- | --- |
| `cargo test --locked --workspace` | 866 passed, 57 ignored |
| `cargo test --locked -p openburseg --features graphical --bin openburseg` | 84 passed, 63 ignored |
| Same client command with `-- --ignored --test-threads=1` | 58 passed initially, five corrected and rerun below |
| Client filters `-- --ignored gameplay_settings_pause bad_battlefield_patterns --test-threads=1` | 2 passed |
| Client filters `-- --ignored title_settings_restores native_startup_returns the_startup_password --test-threads=1` | 3 passed |
| `cargo check --locked -p openburseg --features graphical --bin openburseg` | passed native and with `--target wasm32-unknown-unknown` |
| `cargo check --locked -p openburseg --features graphical,test-support --example render_audit` | passed |
| `node --test web/*.test.cjs` | 15 passed |
| `node tools/check_web_abi.cjs target/ref08/{baseweb,checked}/openburseg.wasm` | identical import and export names and kinds, three probes, five no-stream requests |
| `cargo run --locked -p openburseg-source-check` | passed |

All client tests above used the existing authored or ignored local inputs.
The five stale tests now navigate from the focused Load or Save row and
distinguish the gameplay activation frame (Stop) from the next settings
frame (Abort). No game transition changed. The 57 default workspace skips
include relay, ROM, asset and long-running tests outside this public run.

The renderer audit now selects Graphics and Sound on their current rows
and replaces template 2 in the authored 27-map collection. Appending a map
left selector 2 pointing at a full-size map for a centered mission.
`cargo test --locked -p openburseg --features graphical,test-support --example render_audit centered_stages`
passed one test across four stages. Both release audits completed with 282
composition comparisons, 17 injected faults detected, 70 terrain comparisons,
56 window configurations and 124 software plus 120 native comparisons.

- `cargo run --locked --release -p openburseg --features graphical,test-support --example render_audit`
  on Apple M1 GL 4.1, 960 × 672. Extended p50 across three runs was
  16.653–16.665 ms, capped texture side 4096.
- `cargo build --locked --release -p openburseg --features graphical,test-support --target wasm32-unknown-unknown --example render_audit`
  then `node tools/render_audit.cjs "$PWD/target/ref08/checked/mq_js_bundle.js"`.
  The first 360 s harness timeout expired during profiling. A disposable
  copy under target/ref08/audit-long.cjs used the checkout as root and
  1200 s timeout with identical assertions. Chromium reported 8192
  maximum texture side, 960 × 672, Extended p50 36–41 ms. Timings are
  candidate observations under concurrent load, not regression estimates.
- The final Chromium smoke repeated the baseline procedure using checked
  as the directory name. No data files were served. The normal unfiltered
  offline packaging command still depends on the missing metadata cache.

The client and audit use deny(unsafe_code) with item-level exceptions,
deny(unsafe_op_in_unsafe_fn) and Clippy safety documentation checks.
A disposable untracked synthetic block failed both the inventory and rustc
checks, then was removed. Rustfmt passed on changed Rust files. Workspace
formatting still reports pre-existing differences in cursor.rs, cursor/art.rs,
combat.rs, control.rs and starport.rs. Native and WASM Clippy reported warnings.

`python3 -B tools/campaign_parity/run.py --stock --host --browser --wire`
compared the historical `624b6e8c4bd61e074b9f931b92686a12610956e1` with
the checkout. Each build passed the observer control, 25 campaign tests
and 10 host tests. All 1,456 native records matched. Chromium passed order
vectors and matched 120 authored and 216 local ticks. The local pack was
created only in the runner's ignored temporary directory. No stock output
is included here.

Pending with user approval are Windows and Linux execution, physical
standard and Retina interaction trials, packaged desktop qualification,
a live relay session and comparative device timing, underrun, callback
allocation and peak-memory measurements. The unchanged mixer and synthetic
device tests establish no real-device timing claim.
