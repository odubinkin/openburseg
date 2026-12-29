# Protocol recovery qualification

The [audit](network-protocol-audit.md) uses independently authored game fixtures. This run used macOS arm64 and rustc 1.91.0. The original release tests at `5e3961c` passed both ignored workloads. Their three-seat poll p95 ranged from 48 to 66 µs. The old load test randomized match setup, so use the fixed-input run at `d012168` for comparisons.

## Reproduction

Run the following from the repository root with cached dependencies. The release job records the revision, compiler and hardware. The short parity test checks an aggregate digest over two independent runs with fixed identities, including every post-setup game packet before transport, delivery schedule, projected views by tick and sequence, guest cues and encoded replay checkpoints. Credentials from admission never enter the comparison.

```sh
cargo test --locked --release -p openburseg --lib network::qualification:: -- --include-ignored --nocapture --test-threads=1
cargo test --locked -p openburseg --lib network::server
```

The ordered-link workload uses seed [1, 2, 3], a per-route jitter generator initialized to the seat index, and 0–30 ms jitter. At base RTT 5, 80 and 180 ms, respectively, 0%, 1% and 3% of sends incur an extra RTT. Retry payload is a model. The transport estimate includes WebSocket headers and masks. Neither measures retransmissions. The guest frame timer covers guest processing without rendering. The step timer includes simulation and projection. Poll also includes control traffic and scheduling.

## Recovery boundaries

At 8 polls/s the 4 MiB transfer reaches the 15 s deadline before End. At 10, 30 and 60 polls/s, End arrives after 12,800, 4,266 and 2,133 ms. At 10 polls/s, 21 blocked intervals leave 100 ms for acknowledgement. With 22 blocked intervals the host retries. Two eligible polls per interval at 8 Hz take 8 s in the test harness. Production still sends at most one chunk or End per poll.

The legacy 900,000-byte threshold excludes the 43-byte CaughtUp marker. A 2,049-message burst including that marker still reaches the failed-peer path even below the byte limit. The capacity calculation predicts this outcome without changing admission. A retained suffix is available at 29,999 ms and expires at 30,000 ms. A late Installed from the previous transfer leaves orders locked until the current transfer completes.

## Loopback setup

Build the standalone relay and the data-free guest. The browser tests use the repository's existing Playwright installation and local Chromium. Run the relay in a separate terminal.

```sh
cargo build --locked -p openburseg-relay
cargo build --locked --example network_guest --target wasm32-unknown-unknown --features test-support
BURSEG_BIND=127.0.0.1:18787 BURSEG_ORIGINS=http://127.0.0.1:18788,http://127.0.0.1:18789,http://127.0.0.1:18790 target/cargo/debug/openburseg-relay
```

```sh
export BURSEG_TEST_RELAY=ws://127.0.0.1:18787
export PLAYWRIGHT_BROWSERS_PATH="$PWD/target/web-smoke/browsers"
cargo test --locked -p openburseg --lib socket_matrix -- --ignored --nocapture --test-threads=1
```

The loopback tests run three base RTTs concurrently. The proxy divides delay across both directions and all hops and adds 0–7 ms jitter per read. Each hop reports observed TCP stream bytes including the handshake and WebSocket framing, peak queued bytes and oldest wait. These totals exclude IP and TCP headers. Native guest measurements include a two-second pump stall on the first route. In cross-play the browser stalls for two seconds and then freezes for 15 seconds after refresh. This deliberately exceeds the six-second live connection timeout. The browser resumes with a fresh connection.

## What changed

The relay previously compared the version to a literal v1 header. The game already sent v2. The relay and game now share the current version and reject other versions. Deploy the matching relay before testing a v2 client. The outer envelope still adds nine bytes. On this macOS machine, accepted sockets inherited nonblocking mode and the worker could abandon a delayed WebSocket handshake immediately. Only the worker switches to blocking reads with the existing timeouts. The listener remains nonblocking.

An incoming owned chunk keeps its allocation. Assembly reuses the first chunk, with no second allocation for a one-chunk snapshot. Eight fixture repetitions checked the allocation address, duplicate handling, conflicting bytes and decoded observation. Catch-up inspects the retained suffix by reference before cloning any payload for delivery. A refused tail now makes zero batch clones.

Run the two isolated copy and sizing comparisons with the following command.

```sh
cargo test --locked --release -p openburseg --lib network::stream::checks -- --include-ignored --test-threads=1 --nocapture
```

For 100 scans of 512 generated batches, five runs at `81cfb32` measured 12,785–14,063 µs for serialization and 32–35 µs for the length calculation. The sums agreed on every run. Events of 65,435 and 65,436 bytes fit. At 65,437 bytes, sealing consumes the next sequence, clears history and forces a new snapshot.

In three 2,000-frame samples at `c15fc1f`, stationary producer updates took 37–42 µs total against 1,020–1,085 µs for the full-copy control. A changed view still takes the existing clone path. With one moving unit, candidate copying cost about 0.34 µs per frame. With 96 moving units and health changes, it cost 1.58–1.64 µs per frame. At about 0.01% of the fast step budget, this did not justify a second retained candidate per seat. Validation still precedes commit. The failure test truncates a transaction after an entity removal and two cues, then checks a valid delivery and its duplicate.

## Traffic and timing

The ten-minute normal-speed workload compares both directions of game payload against a full permitted view per guest at 25 Hz. Entries exclude estimated WebSocket framing, simulated retries and relay envelopes.

| Seats | Guest | Game bytes | Reference bytes | Reduction |
| --- | --- | ---: | ---: | ---: |
| 2 | 1 | 2,854,336 | 46,108,600 | 93.81% |
| 2 | All | 2,854,336 | 46,108,600 | 93.81% |
| 3 | 1 | 2,860,936 | 46,108,600 | 93.80% |
| 3 | 2 | 2,860,936 | 46,108,600 | 93.80% |
| 3 | All | 5,721,872 | 92,217,200 | 93.80% |

Idle gameplay batches and pose error were zero in every workload. Across all 18 guest routes, the fixed-input baseline and final tests matched on p50/p95 order latency, recovery stages, maximum frame gaps, peak queue counts and bytes, oldest waits, simulated retries and traffic. The [ordered-link table](network-protocol-ordered.csv) contains the final release samples. Stage times for manual refresh are offsets from the cut. Installed is measured at the host and CaughtUp at the guest. Initial readiness includes the countdown. Profiling totals and host counters are per session and repeat for its second guest.

| Speed with three seats | Step p95 | Poll p95 | Budget | Missed steps on isolated run |
| --- | ---: | ---: | ---: | ---: |
| Normal | 57 µs | 57–58 µs | 20 ms | 0 |
| Fast | 45–49 µs | 46–49 µs | 16 ms | 0 |

## Physical socket observations

The [loopback table](network-protocol-loopback.csv) covers 36 configurations and 54 guest routes. The baseline columns are the first debug matrix after repairing admission and before optimizing batch lengths and idle observations. A v1-only relay cannot supply a working baseline for a v2 client. The other debug columns use the final code with one topology at a time. In Chromium sessions with three seats, guest 1 is native and guest 2 is the browser. Shared host counters appear on the first row per session only. Host timing repeats across its guests. A browser refresh starts at Begin and ends at CaughtUp. Native refresh starts at the request and ends when the guest can order. A resumed browser additionally reports Resume to CaughtUp.

In debug builds the median of guest p95 order samples changed from 136 to 135.5 ms over LAN, from 146.5 to 162 ms over native relay, and from 147.95 to 155.1 ms in mixed browser sessions. Proxy queue ages also varied. At 180 ms base RTT the median per-direction maximum TCP queue wait rose from 56–57 ms to 62 ms on relayed paths. The real-time runs do not establish a latency improvement. The deterministic checks isolate behavior from these scheduler effects.

With all three debug topologies running alongside compilation, the clock discarded 5 ms on one LAN host and 24 ms on one native relay host. Running the topologies separately, one normal-speed three-seat Chromium session at 80 ms discarded 46 ms. The eight-step cap and retry rules are unchanged. The game completed in each case.

The separate release run completed all 36 configurations with zero discarded time. The maximum step p95 was 427 µs on LAN, 300 µs with native relay and 375 µs in browser sessions. The median guest p95 order sample was 132, 159.5 and 152.85 ms respectively. Columns prefixed with `release_` use the release host and native client, with the same debug WASM test driver. To repeat, add `--release` to the socket matrix command. The headless driver measures protocol processing and omits graphics. These loopback measurements do not characterize a remote relay or real retransmission rates.
