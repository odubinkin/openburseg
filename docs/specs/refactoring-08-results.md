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
No local pack was served. Stock gameplay, full hardware timing and other
desktop devices remain pending.
