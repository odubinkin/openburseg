# Multiplayer protocol audit and improvement plan

Static review of `4269cb3` on the network branch. The [original proposal](network.md) supplies qualification targets. The baseline for compatibility is the running code. All changes below are proposals. Timing estimates are arithmetic bounds. No benchmark or live session was run for this review.

**First priority** is to measure recovery from the snapshot cut through the first usable guest frame. A snapshot may fit its own limit while the events accumulated during transfer exceed a separate queue budget. Increasing the snapshot limit would leave that constraint in place.

## Current contract

- [Protocol v2](../../src/network/protocol.rs#L185) uses one binary packet per message with a 19-byte header. [Limits](../../src/network.rs#L31) include that header in the 16 KiB guest and 64 KiB host caps. The [relay envelope](../../relay/src/lib.rs#L52) adds nine bytes on the multiplexed hop. Check the game packet and relay frame at their respective boundaries.
- After compatibility review, seat assignment and readiness, the host prepares views and waits for installation before countdown. Only the [authority](../../src/network/authority.rs#L195) advances play. Preserve the [server clock](../../src/network/server.rs#L921) at 20 or 16 ms per step, including its eight-step debt cap. Never slow the simulation to drain a guest queue.
- [Orders](../../src/network/orders.rs#L451) have a per-seat FIFO of 128, at most 32 executions per tick and 256 cached results. A [resuming guest](../../src/network/client.rs#L220) reports its first pending ID. The [host](../../src/network/server.rs#L603) returns cached results and attempts retained history when applicable. Never automatically resubmit an uncertain command.
- Each seat gets its own filtered view. [Stream observation](../../src/network/stream.rs#L199) batches changes and seals urgent events immediately. [Replica application](../../src/network/stream.rs#L491) checks continuity and commits a validated candidate. Preserve the distinction between simulation tick and event sequence. Preserve visibility, command outcomes, replay checkpoints and the [suppression of live cues during recovery](../../src/network/client.rs#L439).

## Findings and proposed work

### P0. Establish a reproducible baseline

[Load qualification](../../src/network/qualification.rs#L27) adds one RTT to selected deliveries and counts their payload again as retry traffic. Its FIFO preserves ordering. This approximates a delay on an ordered link. It cannot measure actual socket retries or relay congestion. The timed region surrounds server polling, excluding guest processing and socket work. Both load and [bandwidth](../../src/network/qualification.rs#L230) tests are ignored by default.

1. Run both ignored tests explicitly in a dedicated qualification job. Record revision, build profile, hardware, speed, seat count, topology and seed. Keep simulated retry bytes, [estimated WebSocket overhead](../../src/network/transport.rs#L33) and observed per-hop bytes separate.
2. Add test-only counters at cut, first chunk, End, Installed, CaughtUp and first frame able to order in play. Record queue depth in messages and bytes, oldest wait, retries by reason, missed tick budget and time spent in projection, encoding and application. Use aggregate counts and durations only. Exclude credentials, room codes, names, payloads and game content.
3. Run the same authored scenario before and after each change with identical virtual time and input. Compare every accepted command ID, execution tick, receipt, per-seat view digest at matching sequence and tick, ordered cues and replay checkpoints. Compare encoded packets in memory before transport with fixed test identities. Stop on any unexplained difference.

### P1. Check whether a snapshot can finish on time

[Server begin](../../src/network/server.rs#L389) starts a 15 s deadline. [Polling](../../src/network/server.rs#L849) schedules at most one chunk or End per peer per call, provided queued bytes are below two chunks. The [receiver](../../src/network/snapshot.rs#L195) starts its own 15 s clock on Begin. The host also needs the installation response.

At the 4 MiB ceiling, 128 chunks of 32 KiB plus End need 129 eligible polls. Even if the first chunk goes immediately, 128 intervals at 8 polls/s take 16 s. At 10 polls/s they take 12.8 s before any additional stalls. These are boundary cases. Typical snapshot sizes and actual poll frequency remain unknown. A retry takes a fresh cut and can repeat the work.

- Add virtual-clock tests at 8, 10, 30 and 60 polls/s for one chunk, one chunk plus one byte and the transfer ceiling. Use synthetic buffers for pacing tests and valid authored views for installation tests. Include delayed Installed, superseded IDs and a second guest still playing.
- Measure time lost to polling separately from blocked output. First optimize copying within the existing schedule. If pacing remains limiting, evaluate a bounded multi-chunk drain **in a test harness only**. Earlier CaughtUp can change when an order is possible. Keep the production cadence, deadlines, retry count and readiness gates unchanged under this plan.

### P1. Account for the whole recovery burst

[History](../../src/network/stream.rs#L324) retains up to 30 s or 4 MiB per stream. [Catch-up](../../src/network/server.rs#L448) clones the tail and checks its encoded bytes plus existing output against 900,000 bytes. A retained tail can therefore still force a full snapshot. For example, 12 s at 75,000 encoded bytes/s exactly consumes the allowance before existing output. This is a threshold example, not a traffic measurement.

The check omits message count and the final CaughtUp marker. The byte margin covers the marker alone. [Buffer](../../src/network/transport.rs#L60) also caps depth at 2,048. [Server send](../../src/network/server.rs#L199) flags a failed enqueue without returning the failure to catch-up. Downstream [socket channels](../../relay/src/socket.rs#L38) and the [browser inbox](../../web/network.js#L34) hold only 512 messages and 1 MiB each. A stalled consumer could hit the count limit first. These limits apply at different stages and do not prove a disconnect in normal play.

- Add a read-only capacity calculation for tail bytes, packet count, existing output and marker. Compare predictions against actual enqueue outcomes in tests. Exercise 899,999 / 900,000 / 900,001 bytes, 2,047 / 2,048 / 2,049 messages including the marker, and history ages 29,999 / 30,000 ms. Verify resume and post-install paths separately.
- Avoid allocating an entire tail before the byte check. Inspect retained batches by reference, compute lengths, then enqueue in the original order with the existing threshold. Preserve current fallback decisions. Treat any new disconnect, retry or partial-delivery policy as a separate behavior change.
- Exercise a sleeping browser and a healthy sibling on the same host connection. [Native forwarding](../../src/network/native.rs#L486) shares socket capacity across routes while the [browser pump](../../src/bin/multiplayer/browser.rs#L133) reads up to 128 messages per invocation. Measure each guest's order latency and queue age independently. Verify stale transfers never unlock orders or replay old sounds.

### P2. Remove redundant serialization and measure view copies

[Batch encoding](../../src/network/stream.rs#L99) writes a [57-byte identity](../../src/network/view.rs#L6), three 64-bit fields and raw event bytes. Catch-up serializes each batch to measure it and then serializes it again inside the packet. [Sealing](../../src/network/stream.rs#L339) independently uses 81 and 19 for size checks. Repeated constants can drift if layouts evolve.

1. Introduce one allocation-free encoded-length calculation shared by history accounting, sealing and catch-up. Prove equality with actual encoder output on generated batches. Check event lengths 65,435 / 65,436 / 65,437 bytes around the 65,536-byte packet ceiling. Preserve the oversized-update snapshot path and the existing sequence gap.
2. Profile producer view copying and the replica's full candidate clone under idle, movement and crowded combat. If material, reuse scratch storage per seat with explicit reset on replacement or rematch. Keep validation before commit. Test late transaction failure, duplicate delivery and a view with disappearing entities. Failed transactions must leave the previous view and cue output intact.
3. Land each optimization independently only if repeated runs reduce allocations or elapsed time with identical results. Revert the individual change if parity fails or either guest regresses. No wire version, compression, new message, queue limit or gameplay rule change is needed.

## Acceptance and evidence

| Exercise | Required evidence |
| --- | --- |
| Existing [session tests](../../src/network/integration.rs#L49) plus disconnect before and after command execution | Same pending IDs, results, final state, replay and rematch isolation. Cover 32/33 and 128/129 orders and cache eviction. |
| Two and three seats, both speeds, direct LAN, native relay and browser guest | Compare p50/p95 order-to-result, p95 host work, guest frame time, peak queue depth and recovery duration. Repeat at 5/80/180 ms RTT, with jitter, a 2 s stall and 15 s browser suspension. Separate expected timeout cases from healthy sessions. |
| Ten-minute mixed workload and stationary control | Retain the [bandwidth target](network.md#L298) of at least 80% payload reduction against full permitted views at 25 Hz and zero idle gameplay batches. Report each seat and combined host traffic. |
| Three-seat qualification | Check [host simulation plus projection](network.md#L338) p95 below 20 ms normal and 16 ms fast, with no accumulating backlog. Report poll time separately. A passing poll timer alone cannot establish end-to-end latency. |

Use only [independently authored fixtures](../../src/test_fixtures.rs#L521), generated values and simulated clocks. Do not read, copy or commit ROM fragments, extracted assets, real packet captures, private snapshots or replays. Store only scenario descriptions and aggregate measurements. Keep the existing game behavior as the release gate even where an older proposal differs.
