# Private match qualification

All network tests use authored data. No ROM, extracted resources, user save, credentials or external game service are needed. The numbers below are from an Apple M1 (arm64 macOS, Rust 1.91.0, release profile). The native integration tests and Chromium driver use debug builds. The relay also ran on Linux arm64 in Docker Desktop.

## Repeat the checks

Run from the checkout. The library suite includes the direct LAN test with real sockets bound to loopback. Run the longer experiments explicitly.

```sh
cargo test --locked -p openburseg --lib scheduler::replay_tests
cargo test --locked -p openburseg --lib world::scripts
cargo test --locked -p openburseg --lib
cargo test --locked -p openburseg-relay
cargo build --locked -p openburseg --features graphical --bin openburseg
cargo test --locked -p openburseg --features graphical --bin openburseg
node --test web/network.test.cjs
cargo test --release --locked -p openburseg --lib network::qualification -- --ignored --nocapture --test-threads=1
tools/network-compose/run.sh
```

The Compose run uses Docker with BuildKit and Compose v2 or newer with `compose wait`. Image construction needs network access to Docker Hub and crates.io. The Dockerfile allows only Rust sources, manifests and the lockfile into the build context. The script builds a local test image, starts four internal bridge networks and publishes no ports. It removes its containers, networks and volumes on exit. The image and build cache remain available for reuse.

The creator and each guest use separate networks. Each can resolve the TLS endpoint and cannot resolve either other player or the backend relay. nginx forwards WSS to the relay on the fourth network. A one-day certificate is issued inside the stack. Only the test binaries accept its private CA. A read-only invitation mount on each guest stands in for copying the code. The first round has three humans. In the second round a bot replaces one guest. Both rounds passed, including initial load, orders, independent refreshes, surrender, results and replay verification. This exercises network separation on one machine. Public DNS, Internet routing and geographically distributed devices remain unmeasured.

For cross-play, install Chromium as described under [browser checks](../README.md) and use two terminals. In the first, run the following command and stop it after the tests.

```sh
BURSEG_BIND=127.0.0.1:18787 BURSEG_ORIGINS=http://127.0.0.1:18788 cargo run --locked -p openburseg-relay
```

In the second terminal run the following commands.

```sh
cargo build --locked --target wasm32-unknown-unknown --features test-support --example network_guest
export PLAYWRIGHT_BROWSERS_PATH="$PWD/target/web-smoke/browsers"
BURSEG_TEST_RELAY=ws://127.0.0.1:18787 cargo test --locked -p openburseg --lib network::integration -- --ignored --skip isolated_wss --test-threads=1
python3 tools/build_web.py --output target/network-web
```

The WASM driver uses the game socket bridge and guest implementation. It joins alongside a native guest, sends a command, refreshes, freezes for 15 seconds through Chromium's lifecycle API, resumes with its original seat and checks the result. The driver uses a local page on port 18788 and bypasses system proxies. The separate distribution smoke test checks startup and pack selection. No external data is served by the test relay.

## Mixed bandwidth trace

The [fixture](../src/network/qualification.rs) runs three consecutive 200-second phases at 50 Hz for each guest. It starts idle, changes credits and adds 20 buildings, then moves 96 synthetic actors with health changes, impact cues and periodic motion corrections. A manual replacement at 300 seconds includes request, manifest, chunks, acknowledgement and catch-up. The comparison sends the same permitted snapshot 25 times per second. Each row gives aggregate bytes over all guest routes. Down is host to guests. Up is guests to host. Each pair gives encoded payload and estimated WebSocket bytes with framing and client masks. Counts include in-match control traffic. They exclude admission, relay envelopes, TCP/IP and TLS. No retries were injected in this trace.

| Seats | Phase | Batches | Full view bytes | Down | Up |
| --- | --- | ---: | ---: | ---: | ---: |
| 2 | Idle | 0 | 4,120,000 | 9,800 / 10,200 | 3,500 / 4,100 |
| 2 | Building | 998 | 6,496,000 | 167,917 / 172,321 | 7,793 / 8,993 |
| 2 | Combat | 10,000 | 27,840,000 | 2,609,715 / 2,650,115 | 46,500 / 53,100 |
| 3 | Idle | 0 | 8,240,000 | 24,000 / 25,200 | 7,000 / 8,200 |
| 3 | Building | 1,996 | 12,992,000 | 340,234 / 349,442 | 15,586 / 17,986 |
| 3 | Combat | 20,000 | 55,680,000 | 5,223,830 / 5,305,030 | 93,000 / 106,200 |

Total payload fell by **92.60%** for the duel and **92.58%** for three seats. Both exceed the 80% threshold. The idle phase emitted no gameplay batches. Maximum horizontal pose error at equal sampled ticks was zero in the motion trace. The test also verifies replica equality at each published boundary.

## Thirty-minute sessions

A native host runs the real scheduler and three projections. Two guests use ordered in-memory links with deterministic 0–30 ms jitter per direction. A modeled loss adds one RTT to delivery and counts one retry payload. Times advance virtually through startup and over 30 minutes of play. Each row combines two simultaneous guest routes. The first guest stalls for two seconds and requests a manual replacement at 900 seconds. The second keeps playing. The run checks contiguous unique results (448 and 450 orders), empty pending sets, host tick progress and equal final digests per seat.

Order columns give p50 / p95 milliseconds from submission to result. Gap is the maximum interval between guest pumps for each guest in milliseconds. Refresh is the first guest's request to restored controls. Poll is measured host p95 wall time in microseconds including simulation, projection and output generation.

| Speed | RTT ms | Loss | Order A | Order B | Gap A / B | Refresh ms | Poll µs |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 1× | 5 | 0% | 80/100 | 80/100 | 2020 / 20 | 200 | 37 |
| 1× | 80 | 1% | 160/180 | 160/180 | 2020 / 20 | 340 | 72 |
| 1× | 180 | 3% | 240/420 | 240/420 | 2020 / 20 | 520 | 84 |
| 1.25× | 5 | 0% | 64/80 | 64/80 | 2016 / 16 | 176 | 86 |
| 1.25× | 80 | 1% | 144/176 | 144/160 | 2016 / 16 | 352 | 86 |
| 1.25× | 180 | 3% | 240/416 | 240/400 | 2016 / 16 | 544 | 93 |

Aggregate link bytes use the same payload / framed convention. Retry bytes are separate. Peaks are the largest queued application byte counts on any single guest link in each direction.

| Speed | RTT ms | Down | Up | Retry payload | Peak down / up |
| --- | ---: | ---: | ---: | ---: | ---: |
| 1× | 5 | 421,607 / 438,465 | 108,268 / 125,146 | 0 | 1286 / 80 |
| 1× | 80 | 421,607 / 438,465 | 108,268 / 125,146 | 4,701 | 1286 / 80 |
| 1× | 180 | 421,607 / 438,465 | 108,268 / 125,146 | 15,207 | 1286 / 80 |
| 1.25× | 5 | 427,163 / 444,157 | 108,397 / 125,293 | 0 | 1286 / 80 |
| 1.25× | 80 | 426,904 / 443,890 | 108,397 / 125,293 | 4,999 | 1286 / 80 |
| 1.25× | 180 | 427,163 / 444,157 | 108,397 / 125,293 | 16,679 | 1286 / 80 |

Both speeds stayed within their 20 ms and 16 ms tick budgets. These are synthetic simulation and link measurements. Guest pump gaps do not measure GPU frame times. The fixture does not reproduce the CPU cost of a complete campaign asset pack or every Internet congestion pattern. Requalify on each target host platform before publishing platform-specific performance claims.
