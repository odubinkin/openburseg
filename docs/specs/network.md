# Network play for OpenBurseg

**Implementation specification · baseline `b598568` · proposed work.** Two people must be able to finish the same skirmish over an offline LAN or the Internet, each using a local game pack, independent camera, controls, audio and display settings. One desktop player can host a LAN game. Online, both players connect to a public or self-hosted room service. A browser client must be able to join a desktop player through the same online protocol.

The design uses deterministic lockstep. Each client runs the complete match from the same initial state and confirmed commands. A lightweight coordinator fixes the order of those commands. It can run without a graphics device, an asset directory or a copy of the simulation. The first release targets private matches between trusted players. A modified client can inspect hidden units or falsify its report. A ranked service would need a separate authority model.

**Preserve single-player balance.** Only network matches use a fixed maximum of **49 EMC instructions per UNIT pass**. Single-player retains its current camera-dependent 17/49 policy and all existing exceptions. This limit affects how much script work can complete in a scheduled pass. It does not directly set movement speed or reload time. The actual effect on combat balance is unmeasured.

## 1. What players can do

1. Choose **Multiplayer → LAN → Host** on desktop, or **Multiplayer → Internet → Create room**. Show the reachable LAN address and port or a copyable online code. A second player can enter the address or code directly. LAN discovery is optional. LAN play must work with DNS and the Internet disconnected.
2. Show the two seats, display names, measured round-trip time, house choices, readiness and a locally rendered map preview. The creator selects the battlefield, starting credits and game speed. Each player chooses a different playable house from Atreides, Harkonnen and Ordos. The first accepted choice reserves a contested house.
3. Validate both local installations and show a specific remedy for an incompatible client, rules version, map or gameplay pack. Allow a browser player to select their local pack before declaring readiness. Never offer to download data from the other participant.
4. Both players confirm the same setup. The creator starts the match. Show loading, then a countdown after both worlds agree. Neither player can issue orders before the start signal.
5. Each player can produce, build, harvest, move, attack and use supported house abilities. A selection, pan, zoom or menu action takes effect locally even while waiting for a remote command. Show pending orders immediately and distinguish rejection from network delay. Opening options or production leaves the match running. Escape offers **Resume**, **Settings** and **Surrender** with confirmation.
6. Show a waiting indicator on a missing turn, a reconnection countdown on loss of a peer, and an explicit outcome on completion. Offer **Save replay**, **Rematch** and **Leave**. Rematch creates a fresh match ID, seed and ready check. A failed connection or an aborted match must never grant a campaign victory or write a campaign autosave.

Defer public matchmaking, accounts, chat, ranking, host migration, peer-to-peer traversal, rollback prediction, live spectators, human teams, co-op campaigns and joining a running game as a new participant. Reserve a seat for a reconnecting player only.

### Skirmish rules v1

| Decision | Required behavior |
| --- | --- |
| Battlefield | Start with one independently authored symmetric fixture. Ship at least two reviewed map presets. Each preset defines an ID, revision, bounds, terrain recipe, spice, buildable cells, two start positions and facing. Resolve all inputs locally. No campaign events, passwords or carry-over. |
| Starts | Each seat receives a construction yard, refinery and harvester with equal initial health ratios and matching relative positions. Validate footprints, harvester access to spice, access to the opponent and room for a first power plant. Reject an invalid preset before Ready. Alternate start locations on rematch. |
| Settings | Offer 1,000, 2,000 or 5,000 credits per side, default 2,000. Start the prototype at normal speed. Before release offer normal and fast at 1× and 1.25× wall-clock pace. All gameplay timers use logical ticks. Fix settings for the match. |
| Technology | Use one versioned skirmish tech profile with house-specific equipment, prerequisites, costs, power, capacities and unit limits. Both players use the same progression ceiling. Exclude home-base AI and campaign-only cheats. Scripted neutral actors use an explicit owner and hostility table. |
| Vision | Use separate exploration, current sight, detection and powered radar state for each seat. Keep explored terrain after vision is lost. Remove live enemy markers and targeting information when detection expires. A map cell may receive a move order in fog. An explicit enemy target requires current detection. |
| Defeat | At the end of each completed tick, a side loses on surrender or when it has neither a surviving owned structure nor a surviving controllable MCV. Exclude walls, slabs, detached construction products, ruins and structures in lethal destruction. Count a recoverable transported MCV. Check both sides together. Simultaneous defeat is a draw. |
| End | Freeze the last completed tick and compute the final digest. Show victory, defeat or draw only after both reports agree on tick, digest and outcome. A timeout, coordinator loss or unresolved divergence is an unscored abort. |

These are initial product defaults. Any revision affecting simulation or the input timeline changes the compatible rules identifier. Keep the map validator and the rules used by the lobby and headless runner identical.

## 2. Responsibilities and integration

```text
 desktop or WASM client A                         desktop or WASM client B
 input -> local view -> order builder             order builder <- local view <- input
                             |                         |
                           submit                    submit
                             v                         v
                    +-----------------------------------------+
                    | Room coordinator                        |
                    | seats, setup, turns, log, hash barrier  |
                    +-----------------------------------------+
                             | identical committed turns |
                             v                           v
                   session -> simulation       simulation <- session
                             |                           |
                   seat-specific view           seat-specific view
```

Use the existing [Rust workspace](../../Cargo.toml). Proposed module names describe ownership. Keep one implementation of game rules and one implementation of the coordinator state machine.

| Boundary | Contract |
| --- | --- |
| Shared protocol crate | Versioned message types, limits, canonical encoding and golden vectors. No dependency on gameplay assets, rendering or OS networking. |
| Simulation in the engine library | Evolve [World](../../src/world.rs) and [MissionSimulation](../../src/world/scheduler/session.rs). Accept a match definition and local tables. Apply ordered semantic commands, finish one logical tick and expose immutable observations, events and a canonical digest. |
| Session adapter | Local skirmish, replay and network drivers feed the same tick API. The network driver owns the confirmed frontier, pending input, reconnect and replay log. The campaign retains its scenario loader and presentation sequence. |
| Presentation and input | Derive HUD, radar, battlefield, messages and audio from an observation for the local seat. Translate controller and mouse actions into identical commands. Keep tentative placement, drag boxes, hotkeys, cursor, camera and UI preferences here. |
| Coordinator library and server binary | Use the same room logic in the native LAN host and standalone service. The hosting player submits through the same sequencing and validation path as the guest. Only the standalone binary needs to be deployed for online play. |
| Transport | Provide connect, bounded send, poll and close adapters for desktop sockets, browser WebSocket events and an in-memory test link. Keep socket waits and retries outside the frame loop. |

Follow [the project's distribution boundary](../../LEGAL.md). The coordinator receives IDs, compatibility digests, player commands and progress reports. Never send ROM bytes, asset manifests containing local paths, scenarios, scripts, textures, audio, save files, map data or world snapshots. Keep private test captures and local pack outputs out of Git and service logs. Author independent synthetic fixtures for public tests.

## 3. Make simulation independent of the observer

### 3.1 Choose the UNIT limit from the match rules

Bind the rules to the session before constructing the world. Keep the existing [pass policy](../../src/world/scripts.rs#L132) as the single-player path. At [UNIT dispatch](../../src/world/host.rs#L581), select the budget independently of the selected-house script register. The network path must not inspect a camera, fog, ownership or the catalog bit to choose the limit. Keep BUILD at 3 and TEAM at 1 in both modes.

| Session rules | Inside the logical 11 × 8 viewport | Outside, flag `0x800` clear | Outside, flag set |
| --- | --- | --- | --- |
| Single-player, including direct mission start and restored campaigns | 49 | 17 | 49 |
| Network match, including LAN host and guest, Internet and cross-play | 49 | 49 | 49 |

- A local single-player skirmish uses single-player rules. A headless replica of a network match, a network replay and a reconnect use the original network rules even when running offline. Include the rules ID in Prepare, setup hash, checkpoints and replay header. Reject a mismatch before stepping. Disconnecting, opening a menu or returning to the campaign cannot change another session's policy. Avoid process-wide flags and socket-presence tests.
- Retain the [FIELD deadlines](../../src/world/live.rs#L210), including the five-tick script period. Movement, turns and reload keep their existing clocks. A script may wait, halt or return early. Preserve the remaining allowance across suspended callbacks. Completing a callback consumes its instruction once. A resumed pass never receives a fresh budget.
- The [active scheduler frame](../../src/world/scheduler.rs#L417) is transient. Test in-memory resumption separately from save loading. Existing campaign saves require no new mode field. Test loading a delayed unit, playing a network match and returning to the same save. The next pass must still honor the original viewport and flag.
- Pin a synthetic UNIT program with 40 executable instructions before a wait. In single-player, verify a normal off-camera unit stops at instruction 17 and resumes at 18, while a visible or flagged unit reaches the wait in one pass. Under network rules, both replicas reach the wait in one pass with opposite cameras. Exercise callbacks at instructions 17 and 49. Keep the existing [native reference](../../tests/fixtures/mission-replay-v1.tsv) unchanged. Treat any single-player replay drift as a regression.
- Measure network tick costs and combat outcomes for a fixed battle with cameras over and away from the action. Compare orders, shots, losses, RNG draws and state hashes across network replicas. Only compare single-player to its own baseline at the same camera schedule. Cross-mode equality is not a goal.

### 3.2 Remove the single-player authority assumption

A [mission definition](../../src/mission.rs#L544) names one selected house. The [current world](../../src/world.rs#L317) already holds six house slots, but visibility, automation, market state and control paths still contain selected-house behavior. Introduce an immutable roster mapping each seat to a house, controller and team. The local seat belongs to presentation. Never swap `mission.house` before executing each client's code.

| Current coupling | Skirmish requirement |
| --- | --- |
| [Control](../../src/world/control.rs) and [group dispatch](../../src/world/control/group.rs#L264) | Extract transactions taking an explicit issuer, subjects and target. Separate validation from selection. Neither a retained building nor a locally selected unit may supply an implicit command argument. |
| [EMC context](../../src/world/scripts.rs#L98), [relations](../../src/world/rules.rs#L569) and [allegiance](../../src/world/allegiance.rs) | Resolve the actor's effective controller at the start of its pass. Use its controlling house for UNIT register 3 under network rules. Define neutral behavior explicitly. Audit callbacks for human-only branches. Captures and temporary control changes must update order rights and hostility identically for both peers. |
| [Visibility](../../src/world/visibility.rs) and [map overlays](../../src/world/map.rs) | Split shared terrain and occupancy from each house's fog and contacts. Existing observer flags alone cannot stand in for per-seat discovery. Filter rendering, selection, minimap, sound cues and HUD queries by the local seat. |
| [Economy](../../src/world/economy.rs), [starport](../../src/world/starport.rs) and [palace](../../src/world/palace.rs) | Account independently for credits, storage, power, income, queues, delivery links, ability cooldowns and statistics. Use a common stock and price schedule, with per-house carts and deliveries. Derive quotes on a simulation deadline. Browsing a menu cannot consume RNG or reserve stock. |
| [Suspended panels](../../src/world/scheduler/panel.rs) and [mission ending](../../src/world/scheduler/frame.rs#L12) | Return read-only price and construction previews. Recheck affordability and placement at execution. No global wait for a panel. Use the skirmish defeat rule and actual balances. Skip the campaign result ceremony and progression. |

### 3.3 Remaining sources of divergence

A fixed UNIT limit addresses only one source of divergence. Apply the following changes exclusively under network rules. Preserve all single-player paths, including their camera and random draw behavior.

| Source to audit | Required change and regression case |
| --- | --- |
| [Fremen origins and transport](../../src/world/transport/spawn.rs#L201) | Drop camera exclusion for group origins, edge rerolls and idle carrier selection. Keep the scenario domain, bounded attempts and stable fallback order. Choose the first eligible carrier in canonical admission order. Verify identical origins, links and RNG with cameras on opposite edges. |
| [Facility animation](../../src/world/construction/animation.rs#L127) | Compute discovery from per-house sight rules. An animation repaint must never reveal an extra cell because it crosses a viewport. Test a working facility on the fog boundary. |
| [Impact handling](../../src/world/combat/damage/impact.rs#L130) | Under network rules, treat probes beyond physical map bounds as empty and ignore writes there. Never read cursor Y, grid pan, selection, radar overlay or shake state as terrain. Test corner and southern-edge detonations during different UI activity. |
| [Music](../../src/world/scheduler/session.rs#L478) and [camera effects](../../src/world/scheduler.rs#L493) | Give gameplay its own versioned RNG. Run music and cosmetic draws on independent local streams. Audio availability, shake, muted playback, render rate and skipped pictures must leave gameplay draws unchanged. |
| [Frame interruptions](../../src/world/scheduler/frame.rs#L227) and [host clock](../../src/bin/frame_clock/mod.rs) | Feed input only at a completed boundary. Disable asynchronous local input interruption in network passes. Drive logical clocks from committed ticks. A stalled tab may skip drawing and catch up, but cannot discard simulation ticks or invent elapsed time. |

Use integer gameplay math with explicit widths, overflow semantics and stable tie breaks. Iterate by documented admission or entity order. Never derive an outcome from thread scheduling, wall time, hash-map iteration or a platform-sized sentinel. Classify every field read by simulation as shared state or remove that read.

## 4. Commands and the deterministic tick

The existing [input enum](../../src/world/control.rs#L109) encodes context-sensitive button actions. Translate these locally. Only send a resolved gameplay intent. The proposed public API is illustrated below. The coordinator assigns the seat from the connection.

```rust
struct InputBatch {
    turn: u32,
    commands: Vec<OrderIntent>,
}

struct CommittedTurn {
    turn: u32,
    inputs: [InputBatch; 2],
}

fn step_tick(
    state: &mut MatchState,
    tick: u64,
    orders: &[IssuedOrder],
    tables: &GameAssets,
) -> Result<TickReport, SimulationFault>;
```

An order is uniquely identified by match ID, turn, seat and zero-based index in that seat's batch. Use explicit command tags and typed payloads. Encode cells as two unsigned bytes and check playable bounds. Assign monotonically increasing, non-reused `u32` serials per entity kind during deterministic creation. Use a kind tag plus serial on the wire. Retired IDs never identify replacements. [Internal indices and dormant building IDs](../../src/world.rs#L54) depend on host word size and must stay internal.

| Intent family | Required arguments and checks |
| --- | --- |
| Move, attack ground, attack entity, guard, stop, return, harvest, deploy | Sorted unique subject IDs plus the appropriate cell, target ID or no target. Validate controller, current state, capability and target legality for each member. Do not expose internal script orders as player commands. |
| Produce, hold, resume, cancel, upgrade | Facility ID, catalog product ID or queue entry ID as applicable. Check tech, ownership, limits, facility state and actual credits. Debit or refund exactly once. |
| Place, repair, sell | Building or completed product ID and placement origin where applicable. Revalidate footprint, terrain, adjacency and occupancy. Failed placement leaves the completed product available. |
| Starport order, palace action | Facility ID and a sorted list of product/count pairs with quote revision or an ability ID and typed target. Reject stale quotes, unavailable stock, partial purchases and unavailable powers atomically. |
| Surrender | No arguments. Latch the issuer's defeat through the end-of-tick check. |

**Commit semantics**

1. Require the exact next tick and an idle scheduler boundary. Apply the turn's orders only on its first tick. Alternate which seat acts first by turn parity, starting with seat 0 on even turns. Within a seat preserve command order. Within a group use ascending serial order.
2. Check each action against the shared state at execution, after preceding actions. Skip dead or captured group members individually. Reject an entire malformed group at the protocol boundary. A well-formed but illegal action is a deterministic no-op with a local reason, no RNG advance and no debit. A later order for a valid subject follows the same rules as two successive local orders.
3. Advance the existing scheduler one logical step with deterministic deadlines and no observer callbacks that mutate gameplay. Preserve actor traversal and script continuations. A pending engine operation may resume at its saved position without reapplying orders. A permanent fault or exhausted deterministic retry bound aborts both participants with the failing tick and phase.
4. Finalize visibility and the simultaneous defeat check. Publish an immutable observation, order results and local events once. Advance the completed frontier only on success. Suppress past sounds and effects during catch-up. After a terminal tick ignore already buffered later commands.

Example race — both sides try to buy the last unit of shared stock at the same quote. On turn 12 seat 0 wins if eligible. Seat 1 retains its credits. Reversing packet arrival cannot change the result. Repeat on turn 13 with a fresh fixture and expect seat 1 to win.

## 5. Room and wire protocol v1

### Transport and compatibility

Use ordered binary WebSocket messages. Bind a native LAN listener only after **Host**, expose its chosen interface and port, and stop it on room closure. Allow plain WS only on an explicitly selected trusted LAN or loopback. Use WSS online. Browsers connect outbound to a compatible secure endpoint. Do not require a browser to listen, use UDP discovery or bypass mixed-content restrictions. Keep the coordinator URL configurable for self-hosting.

Encode one protocol packet per binary WebSocket message. Allow WebSocket fragmentation and enforce the size limit across fragments. Use little-endian fixed-width integers, explicit numeric tags, length-prefixed UTF-8 and bounded arrays. No native enum layout, pointers, floats or implicit padding. The header carries protocol version `u16`, type `u8`, room ID `u64` and match ID `u64`. Use zero for unassigned IDs. Encode 64-bit values as bytes across the JavaScript bridge. Reject unknown tags, invalid lengths, trailing bytes, out-of-state messages and obsolete match IDs before dispatch.

Use a 3-byte seed matching the current [gameplay stream](../../README.md#L200) and include the RNG version in Prepare. Use length-prefixed strings with a 16-bit byte count. Bound display names to 32 bytes and reject control characters.

The protocol implementation must publish a tag registry and byte fixtures for every variant, including empty input, maximum entity ID, a tick above 2³² and rejection cases. Compare exact bytes on native and WASM. Give rules, protocol, replay schema, canonical state encoding and gameplay RNG independent version fields. Only exact compatible versions play together in v1.

Compute a gameplay fingerprint locally over a versioned list of canonical logical inputs, including script programs, type tables, geometry, movement, rules and skirmish preset definitions. Sort keys, prefix lengths and hash decoded values with BLAKE3-256. Exclude filenames, compression, artwork, audio and locale. Identical desktop and browser packs must match. Compare the selected map digest separately before loading. Use the same canonical encoding for the setup digest.

### State machine and messages

```text
Connected -> Lobby -> Loading -> Countdown -> Playing -> Finishing -> Results
                ^         |                      |   ^                  |
                +---------+                      v   |                  |
                |                              Recovering               |
                +------------------- new match -------------------------+
```

Any active state can terminate with an explicit error. Only the coordinator advances room state. Each broadcast carries the current room revision or match ID as appropriate.

| Phase | Client → coordinator | Coordinator → clients and required behavior |
| --- | --- | --- |
| Connect | `Hello(versions, gameplayDigest, displayName)` | `Welcome` or `Reject(reason)`. Refuse unsupported versions before allocating a seat. |
| Lobby | `Create`, `Join(code)`, `Configure(revision, options)`, `ChooseHouse`, `Ready(revision, mapDigest)`, `Leave` | `RoomState(revision, seats, settings, ready)`. Reject stale edits and a third participant. Increment setup revision and clear both ready flags on any roster or settings change. Ready toggles alone do not increment it. |
| Load | Creator sends `Start(revision)`. Both send `Loaded(setupDigest, stateDigest0)` | `Prepare(matchId, roster, mapId, revision, settings, seed, timing, versions)`. Freeze settings and send each seat its private resume token separately. Mismatch, departure or 60 s loading timeout returns both to the lobby with readiness cleared. |
| Begin | `CountdownAck` | After matching tick-zero reports send `Countdown(3s)`. On expiry and both acknowledgements send `Go`. Missing acknowledgement after 10 s cancels startup. No synchronized wall clock is required. |
| Play | `Submit(turn, commands)`, `Progress(completedTick)`, `Hash(tick, digest)`, `Ping`, `Pong` | `Accepted(turn)`, `Commit(turn, batchesBySeat)`, `HashOK(tick)`, `Waiting`. Commit only contiguous complete turns. Acknowledgement means receipt. Only Commit authorizes execution. |
| Recover | `Resume(token, versions, setupDigest, lastVerifiedTick)`, `CaughtUp(tick, digest)` | `Hold(frontier)`, `ResumePlan(frontier, acceptedTurns)`, bounded `LogChunk` messages, then `Continue` or `Abort`. |
| End | `Result(tick, outcome, digest)`, `Fault(tick, phase, code)`, `Rematch`, `Leave` | First result stops new commits. Require a matching report within 15 s, then broadcast `Final`. A fault or disagreement triggers `Abort`. Two rematch votes reopen the lobby. |

Include structured rejection codes for room full, expired room, stale setup, invalid seat, missing pack, incompatible versions, mismatch, invalid input, rate limit, timeout, coordinator loss, simulation fault and desync. The UI maps each to a local explanation and an available action. Never render arbitrary peer-supplied error text.

### Turn scheduling

- State 0 means the initialized world. One logical tick is 20 ms at normal speed. One network turn contains **two ticks**. Turn `n` covers ticks `2n + 1` and `2n + 2`. Use integer tick numbers everywhere. A client runs at the configured pace up to the end of its contiguous commits.
- Negotiate a fixed lead `L` for the match. Start with 2 turns on LAN and 4 online. During lobby probing take the larger client p95 coordinator round-trip time plus 40 ms of margin. Round up to whole turns at the chosen speed and use at least the starting lead. Cap at 10 turns and warn when the measured delay exceeds that window. No unilateral retiming during play.
- On Go the coordinator commits turns `0..L-1` as empty on both sides. At the **start** of local turn `n`, before checking whether that turn can execute, seal the current input queue once for turn `n+L`. Send one batch even if empty. A waiting client keeps collecting new actions for the next unsealed batch. It cannot resubmit new contents for a sealed turn.
- Store submissions by match, seat and turn. Treat the transmission order as seat 0 then seat 1 in every Commit. Apply the parity rule only at execution. Require the next contiguous submission per seat. A byte-identical retry gets the same acknowledgement. Conflicting duplicates are protocol errors. Do not accept future turns beyond the next uncommitted turn plus `L`. Broadcast exactly one immutable Commit per turn, append it to the room journal and retain until room expiry.
- Never substitute a timeout for an empty batch. At a gap stop before the first missing tick, maintain UI and network activity and show waiting after 250 ms. A late packet can resume the game. Slow rendering may consume several committed ticks per frame within a bounded host work budget. Keep any remaining backlog.
- At every 100th completed tick send a hash and wait for matching `HashOK` before executing the next tick. Buffered commits are still valid. A terminal tick takes precedence over a periodic barrier. If one peer reports a terminal state and the other a nonterminal state at the same tick, abort as a divergence.

**Worked example.** With `L = 4` at normal speed, turns 0–3 run empty through tick 8. At the start of turn 0 each player seals turn 4. Seat 0 sends a group move, seat 1 an empty list. Even if seat 1 arrives first, turn 4 applies seat 0's order exactly once at tick 9. Tick 10 advances without repeating it. If the empty list is missing, both clients can reach tick 8 and neither can enter tick 9. The 160 ms lead excludes waiting for a batch boundary, packet stalls and rendering.

## 6. Integrity, replays and reconnection

### Canonical state

At completed tick boundaries, hash an explicit versioned canonical encoding of gameplay state with BLAKE3-256. Include the setup digest, completed tick and outcome. Use fixed-width little-endian fields, stable variant tags, explicit lengths and presence markers. Preserve semantically ordered lists. Sort unordered collections by canonical key. Encode a dormant admission by rank. Avoid hashing raw struct memory, compressed save files or rendered frames.

| Include in a stable subsystem order | Keep local |
| --- | --- |
| Scheduler phase, deadlines, counters, game RNG state and draw position | Wall time, frame backlog, socket queues and ping |
| Terrain mutations, spice, occupancy, per-house discovery, contacts and alliances | Display zoom, camera position, cursor, UI selection, panel state and HUD interpolation |
| Entity serial counters, allocation and traversal order, units, buildings, teams, paths, orders, damage, transport links and effects affecting gameplay | Render caches, sprites derived solely for presentation, cosmetic effects, music and audio queues |
| Script registers, stacks, program counters, delays, pending gameplay operations, reinforcement queues | Local sound or visual RNG streams and user preferences |
| Resources, power, tech, production, stock, price timers, shipments, ability timers and victory state | Uncommitted commands and private credentials |

Keep subsystem digests and the last 100 per-tick hashes in a local diagnostic ring. A mismatch freezes play. Report the last agreed tick, first differing sampled tick, rules version, subsystem and pending turn numbers. Replay from an agreed local checkpoint to identify the first divergent tick in a controlled comparison. A mismatch between two players has no majority. Never elect the creator's state as a repair source. Do not upload raw state on a fault.

### Local checkpoint and replay formats

- At every 1,000 completed ticks (20 seconds at normal speed), after hash agreement, retain a local checkpoint of deterministic state, match ID, setup digest, encoding version, tick and digest. Keep the most recent two plus the initial recipe. Bound memory and fall back to replay from tick zero if checkpoint creation or validation fails. Reuse [portable codec primitives](../../src/save.rs) only after auditing lengths, enum values and host-sized IDs.
- A replay contains a versioned header with the immutable setup and seed, confirmed turns in order, agreed hashes and the exact terminal tick, outcome and final digest. Include an explicit incomplete marker on abort. Exclude tokens, room codes, network addresses, snapshots, art and pack contents. A replay player must use its own compatible local inputs.
- Play through the same tick API, with independent observation controls. Stop precisely at the recorded terminal tick even if a turn had another tick or the coordinator had committed ahead. Detect truncation, missing turns, extra records, corrupted lengths, incompatible inputs and digest mismatches. Never feed a network payload to the campaign save loader.

### Recovery procedure

1. Exchange application heartbeats every 2 s and progress at least once a second while playing. On close, 6 s without a heartbeat response or 6 s without required input, progress or a barrier report, enter Recovering. Treat a suspended browser tab like any other stalled participant. The coordinator freezes new commits and records frontier `F`, the last tick covered by a contiguous committed turn.
2. Send Hold to reachable seats. Keep both seats, the immutable journal and any already accepted future batches for **60 s**. Use coordinator monotonic time. A valid resume token rebinds only its original seat and match, invalidates the prior connection and rotates the token. A client unable to authenticate before expiry gets no replacement seat.
3. Both clients reach `F` from local state or the newest verified compatible checkpoint at or before `F`. Request missing contiguous turns from the coordinator in bounded chunks. If the checkpoint fails validation, reconstruct from the original recipe and journal. During catch-up suppress order entry and presentation side effects. Check previously agreed hashes locally. Replace an outstanding periodic barrier with comparison at `F`. If a terminal tick occurs earlier, stop there and run the normal result comparison.
4. Compare both CaughtUp reports at the same frontier. On agreement send Continue with the next turn and each seat’s own list of accepted future turns. Never disclose an opponent’s future inputs before both batches are sealed. Restore accepted batches unchanged. Resend locally sealed but unacknowledged batches in order. For next turn `N`, fill every unaccepted gap from `N` through `N+L-1` with the original local batch if available. When unavailable, warn that pending orders may have been lost and explicitly submit an empty batch for that gap. Never replace any committed or accepted batch. Resume capture at `N` for `N+L`, skipping any batch already accepted or sealed.
5. On mismatched digests, expired grace period, unavailable journal or coordinator termination, end unscored with a reason and local diagnostic export. The standalone service keeps a match alive through a creator's client disconnect. Closing the embedded LAN host ends its room. A service restart in v1 loses active rooms. Clients stop after the reconnect deadline if no coordinator responds.

**Recovery fixture.** Drop seat 1 after tick 998, with turns through 501 already committed and its submission for 502 acknowledged. The recovery frontier is tick 1004. Reconstruct through 1004, checking the tick-1000 digest locally if already agreed. Keep the accepted turn 502 input. Fill missing lead submissions, then execute turn 502 at tick 1005 once both batches are committed. Compare final hashes and order counts with an uninterrupted run.

## 7. Coordinator operation and limits

Provide a standalone `openburseg-server` target with configurable bind address, port, allowed browser origins, room cap and idle timeouts. A sample local invocation for the future binary is `openburseg-server --bind 127.0.0.1:8080`. Document WSS termination, the WebSocket upgrade path, endpoint selection, LAN firewall prompts and graceful shutdown. Online clients need only outbound connectivity. A self-hosted installation must start without the game pack and pass a two-client smoke test.

| Resource | Initial v1 limit and behavior |
| --- | --- |
| Room admission | Two seats. Generate a random, unique eight-character room code from an unambiguous 32-character alphabet. The code admits a guest to a free online lobby seat. For direct LAN join the address identifies the hosted room and the host confirms the incoming guest. Use separate unpredictable 128-bit resume tokens. Never log either value. |
| Client input | 16 KiB per reassembled inbound message, 32 commands per turn, 128 subject IDs per command and 32 product rows per purchase. Each batch must also fit the byte cap. Reserve space for the header and order tags. Bound decoded counts before allocation. Split oversized local groups in stable order and show any deferred commands. |
| Server output | 64 KiB maximum per message including journal chunks. Limit each connection's queued output to 1 MiB. Pace journal reads against available capacity. Disconnect a persistently slow consumer into recovery without stalling other rooms. |
| Abuse and storage | Default 64 inbound messages/s per connection with a 128-message burst. Rate-limit join attempts per source separately. Cap each journal at 64 MiB and start with 16 concurrent rooms per process. Reject additional rooms when the configured memory reservation is unavailable. Abort explicitly before journal overflow. Never truncate recovery history silently. |
| Lifetime | Expire an inactive lobby after 10 minutes and a results room after 2 minutes. Erase journal and tokens on room deletion. A creator leaving the pre-match lobby closes it. A guest leaving clears readiness and frees the seat. |
| Operations | Expose readiness and aggregate room counts, bytes, commit latency, wait duration, reconnect success, abort categories and hash failures. Redact user names, credentials, payloads, local paths and raw state. Refuse new rooms while draining. Let active rooms finish or send an explicit shutdown abort. |

Separate protocol checks from in-game legality. The coordinator enforces message shape, phase, seat, sequence, size and rate. Each simulation checks the order against its world. Test malformed frames, invalid UTF-8, bogus lengths, reused tokens, double joins and replayed submissions. Treat health and resource targets as defaults to verify under load. A digest detects accidental disagreement but cannot establish fair play.

## 8. Delivery plan and acceptance

### Implementation blockers and decision tests

There is enough information to start an in-memory lockstep prototype now. Passing a packet exchange test does not establish that two houses are independently playable. Close each gate before accepting its milestone. The linked behavior is present in the baseline. The failure scenarios are tests to run during implementation.

| Gate | Failure to prevent | Required proof |
| --- | --- | --- |
| First playable map · step 03 | The [mission decoder](../../src/mission.rs#L720) accepts campaign selectors 1–27. [WorldMap construction](../../src/world/map.rs#L634) looks up the selected template. A new numeric map ID alone cannot load an independent preset. | Add a network construction path taking validated [template cells and side](../../src/battlefield.rs#L67) plus explicit starts. Keep the campaign parser unchanged. Construct both worlds from the same local recipe, verify terrain and spawn digests at tick zero, then build and harvest on both sides. |
| Equal starts · step 03 | [House initialization](../../src/world/economy.rs#L229) fills a missing quota for the selected house and derives activity from the unit roster. [Construction and discovery](../../src/world/initialization.rs#L243) also privilege one owner. | Supply equal positive quotas, activate both human houses, derive each house's tech and initial sight independently and validate the initial harvester count and pending deliveries. Swap starting positions and house assignments for all three pairings. Compare equivalent opportunities while retaining intended house differences. |
| Production and income · step 03 | [Repair and factory logic](../../src/world/construction/production.rs#L563) adds up to 14 repair points for the selected owner versus 6 or 8 for others, caps production speed for other owners and can route a completed structure through AI rebuilding. [Credit caps](../../src/world/economy.rs#L170) and [refining](../../src/world/refinery.rs#L167) use the shared credit floor differently. Two replicas could agree perfectly on an unfair game. | Use the same human rules on both sides for equal inputs, including manual placement and credit-blocked queues. Test identical damaged facilities, build times, debits, refunds, capacity changes and simultaneous refining. Depleting one house's credits must leave the other's cap unchanged. |
| Orders and observation · steps 03–04 | [Queued-order protection](../../src/world/host/callbacks.rs#L68) checks a single house. [Cursor checks](../../src/presentation/live/cursor.rs#L481), [HUD](../../src/presentation/live/hud.rs#L327) and [radar](../../src/presentation/live/descriptors/radar.rs#L62) still consult that same identity. A second human flag alone cannot fix these paths. | Command either seat through real UI input. Test queue replacement during a script callback, capture, temporary control, loss of sight and return from a panel. Both clients must share a digest while reporting different selections, credits and radar contacts. |
| First LAN game · steps 04–05 | Correct command ordering cannot compensate for local camera, input or RNG reads in gameplay. | Run the observer-independence matrix below and stop on the first differing tick. Prove full replay from setup and commands alone before debugging sockets. |
| Online release · steps 06–07 | Hash barriers, log size and replay time can interrupt an otherwise correct game. | Measure the scheduling and storage cases below. Expose remaining recovery time and abort unscored on expiry. A resource or timing failure blocks the relevant release profile. |
| Cross-play · step 08 | Native tests alone cannot establish WASM equivalence, browser packaging or behavior during tab suspension. | Verify a clean browser release build, pack selection, protocol byte fixtures, the shared replay and suspension recovery. Keep these checks separate from the native LAN prototype. |

### Online capacity tests

- **Barrier latency.** At 1× a 100-tick barrier occurs every two seconds of game time. A synchronous 180 ms wait each time would add roughly 162 seconds to 30 minutes without catch-up. Preserve pacing debt through short hash waits and drain it only with confirmed ticks. Measure achieved game speed, p95 frame gaps and backlog on a clean 180 ms link. Require 30 minutes of logical time within 1% of the configured duration, excluding loading and explicit recovery. If the gate fails, revise and version the barrier protocol before release.
- **Journal size.** At 1×, 30 minutes produce 45,000 turns. A 64 MiB journal allows about 1,491 bytes per turn on average, including both seats and record overhead. Two 16 KiB batches every turn can exhaust that budget in roughly 82 seconds before overhead. The per-message cap alone cannot guarantee a 30-minute match. Test realistic group orders and sustained maximum batches separately. Record the playable duration and verify the explicit overflow abort. Before promising a minimum duration, enforce a compatible sustained input budget or revise storage capacity.
- **Recovery time.** Without a checkpoint, replaying 30 minutes at 1× within the full 60-second grace period requires at least 1,500 ticks/s before download and validation overhead. Measure cold replay and warm recovery on the slowest qualified target. Include elapsed detection, reconnect, journal transfer and digest comparison in the report. Do not promise recovery from a browser reload without a surviving seat token and sufficient time.

### Milestones

Each row is an independently reviewable implementation milestone. The protocol and server harness can use authored toy orders while simulation work proceeds. Integrate them only after the deterministic two-seat gate.

| Step | Requires | Deliverable and exit test |
| --- | --- | --- |
| 01 | Baseline | Introduce session-scoped rules. Prove unchanged single-player 17/49 behavior, fixed network 49/49, unchanged BUILD/TEAM, callback accounting, legacy save loading and return from multiplayer. Require the original campaign replay to pass unchanged. |
| 02 | 01 | Implement the semantic order API and canonical state digest. Two independent headless replicas run 100,000 ticks on a nonterminal synthetic fixture under network rules with equal per-tick hashes and identical observer inputs. Detect a deliberately omitted order and one extra RNG draw at their first differing tick. |
| 03 | 02 | Complete the player-context audit, skirmish loader, per-seat visibility, economy, victory and independent views. Play both seats locally through scripted fixtures. Capture, simultaneous placement, lost vision, starport competition, MCV survival and draw cases pass. |
| 04 | 03 | Connect two independent local sessions over an in-memory coordinator. Repeat the 100,000-tick test with opposing cameras and different frame schedules. Assert identical state to the single-process replay and exact command counts. |
| 05 | 04 | Run two desktop processes on loopback and two machines on an offline LAN. Host, join, reject a mismatched pack, start, fight, surrender, rematch and terminate cleanly. Repeat with seats reversed. |
| 06 | 05 | Run the standalone coordinator without assets. Complete a WSS match from two separate networks using a code and no inbound player ports. Verify isolation of concurrent rooms and bounded memory under a slow reader. |
| 07 | 06 | Qualify recovery, replay playback, local diagnostics and failure paths with the tests below. Prove no accepted command is lost or applied twice. |
| 08 | 07 | Qualify browser-to-desktop, browser-to-browser and mixed native targets. Ship both map presets, final controls, compatibility errors, user instructions and server operating instructions. |

### Required evidence

**Engine regression.** Start from the existing [native replay suite](../../src/world/scheduler/replay_tests.rs) and [test entry points](../../README.md). Keep the existing resize and projection checks. Extend them to vary camera position itself. Use the following baseline commands during implementation.

```sh
cargo test --locked -p openburseg --lib scheduler::replay_tests
cargo test --locked -p openburseg --lib world::scripts
cargo test --locked -p openburseg --lib
```

Add automated protocol, server, two-process and WASM replay tests as those targets land. Record exact reproducible commands in the implementation changes. A skipped platform remains unqualified. Keep public CI independent of private pack data. For local pack comparisons report aggregate differences only.

| Test | Stimulus | Pass condition |
| --- | --- | --- |
| Observer independence | Same commands and seed, different cameras, cursor, UI panels, shake, music, zoom and 30/60/120 Hz presentation. Include facility activity, palace deployment, carrier reuse and edge blasts. | Identical canonical hashes at every completed tick. No hidden enemy markers, production or sound leaks in either seat's observation. |
| Cross-platform | Same authored 100,000-tick trace on macOS, Linux, Windows and WASM. Include IDs above 16 bits, dormant admissions and long-running timers. | Identical canonical bytes for fixtures and all sampled digests. Check count and terminal marker as well as matching prefixes. |
| Network conditions | Run 30-minute matches at 5, 80 and 180 ms client-to-coordinator RTT, up to 30 ms jitter, and 0%, 1% and 3% simulated link loss below the reliable transport. Inject duplicate application messages, an input gap and a 2 s stall. | No divergent tick, guessed input, duplicated order or permanent deadlock. Record p50/p95 command latency, time waiting, bytes per second and peak journal size for each run. |
| Recovery and faults | Drop either seat before and after acknowledgement, during a hash barrier and during catch-up. Suspend a browser for 15 s, then repeat beyond 60 s. Corrupt a checkpoint and stop the LAN host. | Within grace, identical final state and command counts after successful catch-up. Expiry or host loss gives a clear unscored result. A stale token cannot take a seat. |
| Divergence | Perturb one replica's RNG, entity order or rule data. Tamper with a replay or use an incompatible map. | Reject incompatible setup before Go. Stop runtime disagreement at the next barrier or terminal tick. Preserve enough local evidence to identify the first changed subsystem. |
| Performance | Record host hardware, build mode, fixture and release-build tick costs for a crowded battle. Exercise all configured rooms for 30 minutes with normal traffic and periodic recovery. | At 1× target p95 simulation time below 20 ms on the declared minimum target, at 1.25× below 16 ms. No growing tick backlog on a clean link, unbounded memory use or cross-room stalls. Publish measurements before enabling fast mode. |

**Rollback.** Allow the multiplayer menu and the server to be disabled independently during rollout. Offline campaign startup, saves and options must work without a network connection. If single-player changes, block the release and restore the original single-player path. Do not regenerate the campaign baseline to accommodate a multiplayer change. Never change a running room's rules or replay compatibility in place. Keep affected versions separate and tell players when a matching build is required.
