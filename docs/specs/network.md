# Network play for OpenBurseg

**Implementation specification · engine baseline `b598568` · proposed work.** One player hosts a match for two or three distinct houses. Only the host advances the world. Guests send orders and render the results from their own event streams. At any time a connected player can request a complete, current copy of everything their seat is entitled to see.

The normal path carries changes and short-lived events. A full snapshot initializes a guest or repairs its replica. The host keeps playing while a guest synchronizes. Desktop hosts support direct LAN and Internet rooms. An Internet relay forwards messages between outgoing connections. Desktop and browser guests use the same gameplay protocol.

## 1. Room, players and victory

### Seats and host controls

**Three occupied seats maximum, including the host and any bot.** The desktop creator owns seat 0. Seats 1 and 2 are initially open. Each occupied seat with a confirmed choice reserves exactly one [playable house](../../src/mission.rs#L58). Atreides, Harkonnen and Ordos can each appear once. All participating houses oppose each other. There are no implicit alliances or campaign opponents.

| Starting roster | Human connections including host | Starting positions | Availability |
| --- | ---: | ---: | --- |
| Host and one guest | 2 | 2 | Default duel. The unused house stays out of play. |
| Host and two guests | 3 | 3 | Three-way match. All three houses are occupied. |
| Host, one guest and one bot | 2 | 3 | Three-way match only after the host selects **Add bot**. |

- Only the host can **Add bot**, **Remove bot** or choose its house in the lobby. Default to no bot. A bot occupies a free seat immediately and counts toward the same cap as a person. The host may reserve it before the first guest joins. Never displace a person, add a second bot, fill a vacant slot automatically or replace a disconnected player.
- Let each human choose their own house. When adding a bot, suggest a free house and let the host confirm. With two houses reserved, offer only the remaining one. Reject a contested seat or duplicate house atomically. A full room must show why another player cannot join. Only the host can free a bot seat for a person.
- All configuration changes carry the expected lobby revision. Serialize mutations at the host, including simultaneous joins and bot requests. On a successful change increment the revision, invalidate human readiness, recompute valid spawn layouts and broadcast the accepted roster. Reject stale requests with the current revision. Enforce these checks even when a guest fabricates host-only messages.
- Require at least two humans for this network release. Validate bot readiness on the host. A bot has no network connection, credentials, latency, Ready button or snapshot acknowledgement. Lock seats at start. Do not allow a fourth participant, mid-game replacements or controller changes.
- A rematch creates a new match ID and ready check. Keep speed and credits, draw a different map and new starts, clear the bot by default and require an explicit host choice to include it again. No previous token, order or event may affect the new match.

### Player flow

1. Choose **Multiplayer → LAN → Host** or **Multiplayer → Internet → Create room**. Display the LAN address and port or a copyable room code. Join by address on desktop or by code on desktop and browser. Show occupied seats, houses, bot label, readiness, latency, map preview, speed and starting credits.
2. Validate the local pack, versioned presentation catalog, map preset and supported protocol before Ready. Show which input is missing or incompatible. Browser users select their own local pack. No peer provides a download.
3. When all human seats are ready for one revision, the host closes admission, constructs the world once and sends each guest its initial view. Start the countdown only after all guests install tick zero. Cancel back to the lobby after 60 seconds of failed initialization or a pre-start departure. Accept orders only after Go.
4. Selection, scrolling, zoom, options, production browsing and pending order markers respond locally. Opening a menu never freezes the match. Distinguish a rejected order, an interrupted connection and a state refresh. Provide **Request full state** and **Surrender** with confirmation for surrender.
5. Show elimination separately from the match result. A remaining player can continue when another is eliminated. Offer **Save replay**, **Rematch** and **Leave** after the final result. Keep network play separate from campaign progression, local campaign saves and passwords.

### Skirmish rules v4

Apply [campaign orders and audio](multiplayer-orders-and-audio.md) independently for each participant. Only visible enemies can trigger contact and destruction announcements.

| Decision | Required behavior |
| --- | --- |
| Battlefield | Randomly draw a full-size campaign terrain independent of roster size. Resolve it locally and verify the terrain and candidate origins during setup. Only the host can refresh the map. Preview terrain without markers. At launch draw an ordered pair or triple of yard origins at least 30 cells apart from the six candidates. Block Start on a mismatch. |
| Starts | Give every participating house a construction yard, refinery and harvester at matching health ratios. Each additional refinery dispatches its own harvester by carryall using the campaign delivery and retry rules. Check non-overlapping footprints, room for a power plant, reachable spice and ground access between every pair. Verify all assignments of houses to start positions. |
| Settings | Offer 1,000, 2,000 or 5,000 credits per house, default 2,000. Default speed is 1×. Qualify 1.25× separately. Use one versioned technology profile and equal progression ceilings, retaining intended faction-specific units, costs and abilities. |
| Vision | Keep discovery independent per house. Explored cells remain visible for the match, including live terrain, units, buildings and effects, even after the last scout leaves or dies. Losing contact requires leaving explored territory or otherwise ceasing to be observable. Powered radar remains separate. A move into fog is legal. Targeting an enemy by ID requires current detection. |
| Elimination | At the end of each completed tick evaluate every active seat together. Eliminate on surrender or having neither a surviving owned structure nor a recoverable MCV. Exclude walls, slabs, ruins, detached products and structures in lethal destruction. Count an owned recoverable MCV in transport. |
| Cleanup | Mark all losses before cleanup. Cancel the eliminated seats' pending commands, production and deliveries. Retire their remaining assets without explosion, reward or transfer. Resolve temporary control links and release reservations. Preserve damage already committed. Emit public elimination notices without hidden coordinates. |
| Outcome | With two or more survivors, play continues. The last surviving seat wins, even if it belongs to the bot. Zero survivors on the same tick is a draw. The host freezes the terminal tick and broadcasts the outcome once. No peer vote is required. |

A defeated local host must keep serving a match between the other two players. Disable its controls, freeze its last permitted battlefield view and continue public status updates. Apply the same viewing rule to a defeated guest, who may also leave. **Surrender** relinquishes a seat. **Close hosted match** ends the process after an explicit warning and aborts an unfinished match for everyone. A guest disconnect alone follows the grace policy in section 6.

## 2. Architecture and ownership

```text
 Host input ───────┐                 Guest input ── orders ──┐
 Optional bot ─────┴──────► host command queue ◄─────────────┘
                                  │
                        one MissionSimulation
                                  │ completed tick
                         project by seat
                      ┌───────────┼──────────────┐
                 local view   guest A view   guest B view*
                      │            │              │
                   renderer    independent events and snapshots
                                   │              │
                              replica A      replica B*
                                   │              │
                              renderer       renderer

 * A bot can take either guest seat. It reads its view on the host.
```

The host owns time, random draws, scripts, orders, routes, collisions, projectiles, combat, economies, AI, sight and results. A guest runs no simulation, pathfinding or combat logic. It can drop rendered frames without slowing another seat. No empty input packets, tick confirmations from every player or shared RNG stream are required.

| Proposed boundary | Responsibility |
| --- | --- |
| Host session in the [engine library](../../Cargo.toml) | Own one [World](../../src/world.rs) and [MissionSimulation](../../src/world/scheduler/session.rs), roster, match rules and order queues. Expose a completed-tick observation. Keep networking outside the scheduler. |
| PlayerWorldView | Immutable, seat-filtered state used by the host presentation, bot input and network encoder. Project for the whole permitted battlefield independently of camera and screen size. |
| WorldReplica | Apply one snapshot and subsequent events to materialize the same view on a guest. Expose read-only presentation queries. Keep interpolation, local selection and pending input outside replicated state. |
| Shared presentation | Adapt [MissionFrames](../../src/presentation/live/frames.rs#L223), [HUD](../../src/presentation/live/hud.rs#L297), [cursor](../../src/presentation/live/cursor.rs#L481) and [radar](../../src/presentation/live/descriptors/radar.rs#L62) to query a view instead of reaching into a simulation. Preserve the campaign adapter. |
| Protocol and transport | Shared bounded codecs, native and WASM adapters, in-memory test transport and independent per-guest output queues. Never wait for a socket on the host tick path. |
| Relay service | Allocate room codes, attach connections and route explicitly addressed messages. The host decides every seat grant, game rule and result. The relay needs no assets, game library, simulation or persistent game history. |

**First feasibility test.** Render one authored match twice using the same local assets and camera. Feed one renderer a direct seat projection and the other a snapshot plus event playback. Cover moving units, rotation, shots, selection, placement, production progress, radar, fog, cargo and destruction. Remove any guest dependency on a mutable World or live script context before adding sockets. Compare view fields before interpolation, then compare display observations at the same sample tick.

Respect [the project's data boundary](../../LEGAL.md). Send preset IDs, runtime changes and logical visual or sound identifiers. Resolve the underlying terrain preset, tables, artwork, scripts and sounds locally. Never transmit ROM bytes, original map files, scripts, pack contents, rendered frames, campaign saves or unrestricted world dumps. Use independently authored fixtures in Git.

## 3. Host simulation and fairness

### 3.1 Choose the UNIT limit from the match rules

Bind the rules to the session before constructing the world. Keep the existing [pass policy](../../src/world/scripts.rs#L132) as the single-player path. At [UNIT dispatch](../../src/world/host.rs#L581), select the budget independently of the selected-house script register. The network path must not inspect a camera, fog, ownership or the catalog bit to choose the limit. Keep BUILD at 3 and TEAM at 1 in both modes.

| Session rules | Inside the logical 11 × 8 viewport | Outside, flag `0x800` clear | Outside, flag set |
| --- | --- | --- | --- |
| Single-player, including direct mission start and restored campaigns | 49 | 17 | 49 |
| Host simulating any network seat, including the bot | 49 | 49 | 49 |

- Any local single-player skirmish uses single-player rules. Bind a network rules ID to the host session, setup, snapshots and replay header. A reconnect restores a view and a replay plays recorded events. Neither starts another simulation. Disconnecting, opening a menu or returning to the campaign cannot change another session's policy. Avoid process-wide flags and socket-presence tests.
- Retain the [FIELD deadlines](../../src/world/live.rs#L210), including the five-tick script period. Movement, turns and reload keep their existing clocks. A script may wait, halt or return early. Preserve the remaining allowance across suspended callbacks. Completing a callback consumes its instruction once. A resumed pass never receives a fresh budget.
- The [active scheduler frame](../../src/world/scheduler.rs#L417) is transient. Test in-memory resumption separately from save loading. Existing campaign saves require no new mode field. Test loading a delayed unit, playing a network match and returning to the same save. The next pass must still honor the original viewport and flag.
- Pin a synthetic UNIT program with 40 executable instructions before a wait. In single-player, verify a normal off-camera unit stops at instruction 17 and resumes at 18, while a visible or flagged unit reaches the wait in one pass. Under network rules, two separate host test runs reach the wait in one pass with opposite cameras. Exercise callbacks at instructions 17 and 49. Keep the existing [native reference](../../tests/fixtures/mission-replay-v1.tsv) unchanged. Treat any single-player replay drift as a regression.
- Measure network tick costs and combat outcomes for a fixed battle with cameras over and away from the action. Compare orders, shots, losses, RNG draws and state hashes between those host test runs. Only compare single-player to its own baseline at the same camera schedule. Cross-mode equality is not a goal.

### 3.2 Separate houses and controllers

A [mission definition](../../src/mission.rs#L544) names one selected house. The [current world](../../src/world.rs#L317) already holds six house slots, but visibility, automation, market state and control paths still contain selected-house behavior. Introduce an immutable roster mapping each seat to a house, controller and team. The host binds network connections to seats and uses the roster to resolve controller rights. Never switch `mission.house` to impersonate the current issuer.

| Current coupling | Skirmish requirement |
| --- | --- |
| [Control](../../src/world/control.rs) and [group dispatch](../../src/world/control/group.rs#L264) | Extract transactions taking an explicit issuer, subjects and target. Separate validation from selection. Neither a retained building nor a locally selected unit may supply an implicit command argument. |
| [EMC context](../../src/world/scripts.rs#L98), [relations](../../src/world/rules.rs#L569) and [allegiance](../../src/world/allegiance.rs) | Resolve the actor's effective controller at the start of its pass. Use its controlling house for UNIT register 3 under network rules. Define neutral behavior explicitly. Audit callbacks for human-only branches. Captures and temporary control changes must update order rights and hostility for every affected seat. |
| [Visibility](../../src/world/visibility.rs) and [map overlays](../../src/world/map.rs) | Split shared terrain and occupancy from each house's fog and contacts. Existing observer flags alone cannot stand in for per-seat discovery. Filter rendering, selection, minimap, sound cues and HUD queries by the local seat. |
| [Economy](../../src/world/economy.rs), [starport](../../src/world/starport.rs) and [palace](../../src/world/palace.rs) | Account independently for credits, storage, power, income, queues, delivery links, ability cooldowns and statistics. Use a common stock and price schedule, with per-house carts and deliveries. Derive quotes on a simulation deadline. Browsing a menu cannot consume RNG or reserve stock. |
| [Suspended panels](../../src/world/scheduler/panel.rs) and [mission ending](../../src/world/scheduler/frame.rs#L12) | Return read-only price and construction previews. Recheck affordability and placement at execution. No global wait for a panel. Use the skirmish defeat rule and actual balances. Skip the campaign result ceremony and progression. |

### 3.3 Exclude host camera and preferences from gameplay

The host must gain no gameplay advantage from watching a particular area. Apply the following changes exclusively under network rules. Preserve all single-player paths, including their camera and random draw behavior.

| Source to audit | Required change and regression case |
| --- | --- |
| [Fremen origins and transport](../../src/world/transport/spawn.rs#L201) | Drop camera exclusion for group origins, edge rerolls and idle carrier selection. Keep the scenario domain, bounded attempts and stable fallback order. Choose the first eligible carrier in canonical admission order. Verify identical origins, links and RNG with cameras on opposite edges. |
| [Facility animation](../../src/world/construction/animation.rs#L127) | Compute discovery from per-house sight rules. An animation repaint must never reveal an extra cell because it crosses a viewport. Test a working facility on the fog boundary. |
| [Impact handling](../../src/world/combat/damage/impact.rs#L130) | Under network rules, treat probes beyond physical map bounds as empty and ignore writes there. Never read cursor Y, grid pan, selection, radar overlay or shake state as terrain. Test corner and southern-edge detonations during different UI activity. |
| [Music](../../src/world/scheduler/session.rs#L478) and [camera effects](../../src/world/scheduler.rs#L493) | Give gameplay its own versioned RNG. Run music and cosmetic draws on independent local streams. Audio availability, shake, muted playback, render rate and skipped pictures must leave gameplay draws unchanged. |
| [Frame interruptions](../../src/world/scheduler/frame.rs#L227) and [host clock](../../src/bin/frame_clock/mod.rs) | Feed input only at a completed boundary. Disable asynchronous local input interruption in network passes. Advance in fixed 20 ms logical steps at normal speed. Keep elapsed-time debt bounded and measure overload. Guest tab suspension cannot interrupt a pass. |

### 3.4 Existing blockers for three independent houses

| Area | Failure to prevent | Required proof |
| --- | --- | --- |
| First playable map | The [mission decoder](../../src/mission.rs#L720) accepts campaign selectors 1–27. [WorldMap construction](../../src/world/map.rs#L634) looks up the selected template. A new numeric map ID alone cannot load an independent preset. | Add a network construction path taking validated [template cells and side](../../src/battlefield.rs#L67) plus explicit starts. Keep the campaign parser unchanged. Construct the selected layout on the host, verify each initial projection and build and harvest from every start. |
| Equal starts | [House initialization](../../src/world/economy.rs#L229) fills a missing quota for the selected house and derives activity from the unit roster. [Construction and discovery](../../src/world/initialization.rs#L243) also privilege one owner. | Supply equal positive quotas, activate all occupied houses, derive each house's tech and initial sight independently and validate the initial harvester count and pending deliveries. Swap starting positions and house assignments for every pair and all three-house permutations. Compare equivalent opportunities while retaining intended house differences. |
| Production and income | [Repair and factory logic](../../src/world/construction/production.rs#L563) adds up to 14 repair points for the selected owner versus 6 or 8 for others, caps production speed for other owners and can route a completed structure through AI rebuilding. [Credit caps](../../src/world/economy.rs#L170) and [refining](../../src/world/refinery.rs#L167) use the shared credit floor differently. | Apply the same economic rules to every seat, including manual placement and credit-blocked queues. Test identical damaged facilities, build times, debits, refunds, capacity changes and simultaneous refining. Depleting one house's credits must leave any other cap unchanged. |
| Orders and observation | [Queued-order protection](../../src/world/host/callbacks.rs#L68) checks a single house. [Cursor checks](../../src/presentation/live/cursor.rs#L481), [HUD](../../src/presentation/live/hud.rs#L327) and [radar](../../src/presentation/live/descriptors/radar.rs#L62) still consult that same identity. A second human flag alone cannot fix these paths. | Command each human seat through real UI input. Test queue replacement during a script callback, capture, temporary control, loss of sight and return from a panel. Compare each replica only to its own projection. Selection, credits and contacts may differ across seats. |
| Two-side aggregation | [Technology](../../src/world/economy.rs#L247), [income](../../src/world.rs#L372) and [building totals](../../src/world/scheduler.rs#L415) use two groups. [Relationships](../../src/world/rules.rs#L569) depend on the selected house. | Use per-house technology, counts, statistics and outcomes. Evaluate hostility by pair. If B builds a factory, C gains no prerequisite. Verify all three can target one another. After A is eliminated, B and C must remain enemies. |
| Shared capacity | [Allocation](../../src/world/allocation.rs#L726) combines per-owner quotas with a global budget of 70 general building records and special allocation paths. | Validate the chosen limits and reserved capacity with three bases, transports and simultaneous construction. A failed allocation must leave credits, queues and reservations consistent. Exercise admission, retirement and reuse under load. |

### 3.5 Optional bot chosen by the host

Use one standard difficulty in v1. Drive the bot from its own permitted observation and a bounded decision loop on the host. At every 25th completed tick, evaluate the bot's needs and enqueue up to four ordinary orders for the next tick. Bound candidate searches, preserve work between decisions and keep bot choices on a separate seeded random stream. Do not give the bot extra credits, accelerated production, hidden locations or a path around command validation.

The bot must be able to restore harvesting, supply power, build and place production facilities, produce an affordable force, defend its base, scout when no target is known and attack a detected enemy. It must reassess targets when sight is lost or a house is defeated. A stuck placement or a failed purchase must allow other decisions on the next cycle. Stop issuing commands immediately upon elimination.

Review [AI product selection](../../src/world/construction/catalog.rs#L657) for reuse. The existing [production helper](../../src/world/construction/production.rs#L712) directly mutates state, [contact handling](../../src/world/visibility.rs#L414) can latch automation and [the scheduler](../../src/world/scheduler/frame.rs#L389) can invoke it. In network games use the roster as the sole source of controller identity. Disable duplicate campaign automation for both the bot and humans. Retain normal unit-level behavior for all houses. Removing a bot before launch must leave no bot controller, reserved spawn or scheduled order.

## 4. Orders and host execution

Translate [button input](../../src/world/control.rs#L109) locally into semantic orders. Never send a mouse position, raw button, drag rectangle or selection state as authority to modify gameplay. A host click, a bot action and a guest submission use the same validation and execution path.

```text
Order         (matchId, commandId, intent, subjects, arguments)
OrderResult   (matchId, commandId, appliedTick, status, perSubjectResults)
```

| Intent family | Required arguments and checks |
| --- | --- |
| Move, attack ground, attack entity, guard, stop, return, harvest, deploy | Sorted unique subject IDs plus the appropriate cell, target ID or no target. Validate controller, current state, capability and target legality for each member. Do not expose internal script orders as player commands. |
| Produce, hold, resume, cancel, upgrade | Facility ID, catalog product ID or queue entry ID as applicable. Check tech, ownership, limits, facility state and actual credits. Debit or refund exactly once. |
| Place, repair, sell | Building or completed product ID and placement origin where applicable. Revalidate footprint, terrain, adjacency and occupancy. Failed placement leaves the completed product available. |
| Starport order, palace action | Facility ID and a sorted list of product/count pairs with quote revision or an ability ID and typed target. Reject stale quotes, unavailable stock, partial purchases and unavailable powers atomically. |
| Surrender | No arguments. Latch the issuer's defeat through the end-of-tick check. |

1. Bind the sender to a seat using the authenticated session. Ignore any attempt to claim a different issuer. Use strictly increasing command IDs starting at 1 per seat and match. Require contiguous submissions. Reject a gap with the expected ID. Validate lengths and types before queuing.
2. At each tick boundary take the orders already in the queue. Arrivals during a pass wait for the next boundary. Rotate first priority by tick over the fixed roster, skip eliminated seats, retain issuer order and process a group in ascending ID order. Never wait for missing player input. Limit each seat to 32 orders per tick with a bounded FIFO and explicit overload rejection.
3. Resolve the seat's visible IDs to host entities and validate current control, sight, bounds, tech, resources and availability at execution. A stale or hidden target returns a generic unavailable result without revealing whether it died. Skip ineligible group members individually. Reject malformed groups as a whole. Reserve or charge each economic transaction once. Process the entire tick, including simultaneous losses, before publishing effects.
4. Record the definitive outcome with the command ID. Confirm success only after commit. A rejected gameplay action also consumes its ID. Report the result privately and publish resulting changes to every entitled seat. An acknowledgement clears a pending indicator. Only replicated changes update authoritative balances or positions.
5. Track the highest finalized ID and a bounded cache of the last 256 outcomes for each seat across refreshes and reconnects. An exact retry of a pending command cannot enqueue it twice. Replay a cached result for a finalized retry. Reject a conflicting payload under the same cached ID. For an older finalized ID return `AlreadyFinalized` and offer a snapshot. Never execute an old ID again.

When two players request the final unit of shared stock, one transaction wins in host execution order. The loser keeps their credits. Retrying the winning command after losing the response cannot buy a second unit. A third house sees the updated public stock and no private receipts.

## 5. Replication by event

### 5.1 Produce the smallest complete update

At each completed tick project the authoritative world separately for every occupied seat. Filter **before** diffing, serializing, caching or logging. Start with a reference implementation comparing consecutive projections. Introduce dirty sets only after the reference and optimized paths produce equivalent views. Never infer a change merely from a submitted order. AI, harvesting, script callbacks, damage and timed effects also generate events.

Maintain an independent ordered stream per human seat. Use dense per-seat sequence numbers, beginning at 1 for the first nonempty batch after tick zero. The key is `(matchId, seat, streamId, seq)`. A new match or explicitly reset stream gets a new ID. A normal snapshot keeps the same stream. Unseen changes cannot consume sequence numbers in another player's feed.

```text
EventBatch {
    streamId, seq, previousSeq, throughTick,
    events: [ { effectiveTick, kind, payload }, ... ]
}
```

- Flush changed fields within two logical ticks, about 25 batches/s at 1×. Flush elimination, result and urgent visibility loss promptly. No changes means no gameplay packet. Heartbeats and solicited control replies are separate. Do not send routine whole-world snapshots or a position for every unit every tick.
- Accumulate per-tick transitions in order. Coalesce repeated absolute values for one field only when no intermediate event depends on them. Preserve creation, reveal, visibility loss, destruction, ownership changes and one-shot cues. Assign a sequence after sealing. Never rewrite a sealed batch.
- Install a batch atomically. Require the expected stream, `previousSeq == appliedSeq` and `seq == appliedSeq + 1`. Ignore exact duplicates. On a gap, an invalid reference, conflicting duplicate or malformed transaction, keep the last complete view, suspend new orders and request recovery. Never apply half a batch. Acknowledge applied progress cumulatively without blocking simulation.
- Use per-seat opaque handles with a kind tag and a monotonically allocated 32-bit serial. Never expose [platform-sized IDs or dormant slots](../../src/world.rs#L54). On lost enemy contact revoke the handle. Allocate a new handle on reacquisition. A newly visible entity carries all its display fields. A stale command cannot affect a replacement object.

### 5.2 Event vocabulary

| Events | Required payload and behavior |
| --- | --- |
| `EntityAppeared`, `EntityChanged`, `ContactLost`, `EntityRemoved` | Handle, type, owner and visible fields on appearance. Later changes use a field mask and absolute values for health, pose, activity, cargo and visible status. On loss clear selection, target references, queued drawing and radar markers. Only report a witnessed removal. |
| `MotionStarted`, `MotionChanged`, `MotionStopped`, `PoseCorrected` | Tick-stamped position, short motion segment, heading, turret and animation. On stop or correction apply an exact anchor. Never send a hidden destination, order queue or full enemy route. |
| `ProductionChanged`, `EconomyChanged`, `MarketChanged`, `AbilityChanged` | Owner-only balances, storage, power, queue entries, fractional progress, rates, blocked state, legal products, placement options, deliveries and cooldowns. Publish public quotes with a revision. Never expose another seat's build queue. |
| `TerrainChanged`, `VisionChanged`, `RadarChanged` | Changed cell runs, discovered terrain, current spice, overlays, sight masks and visible radar contacts. Refresh every explored cell. A change under fog stays hidden until observable. |
| `ProjectileAppeared`, `EffectStarted`, `EffectEnded`, `Cue` | Authorized logical effect or sound type, visible source if permitted, position, start tick and duration as needed. Represent persistent projectiles and effects in the view. Reproduce transient cues once using batch sequence and event index. Omit hidden source IDs and coordinates. |
| `SeatEliminated`, `MatchEnded` | Public seat, tick and allowed reason or final result. Terminal state remains available from the full-state path even when the last batch was missed. |

Do not emit a hit or sound with an invisible attacker's coordinates. The victim may observe damage to its own unit. When a target vanishes into fog, its later hidden destruction produces no follow-up removal for that viewer. If A sees B and C does not, only A gets the new contact. Neither a guest request nor the bot can select another seat's view.

### 5.3 Motion without a second simulation

Use [logical subcell coordinates](../../src/world/geometry.rs#L1) with 256 units per cell. Distinguish off-map and transported states explicitly. Keep signed coordinates for edge trajectories. A movement event gives a tick, start pose, direction, speed and a short validity horizon. Only the displayed pose is interpolated. It cannot decide a collision, target, hit, path or arrival.

Start with a two-tick interpolation buffer. Bound extrapolation to five ticks, then hold the last safe pose. Send a new anchor before the segment expires while motion continues, and immediately on a turn, obstruction, transport, stop, change in speed or correction beyond eight subcell units. Never interpolate across concealment, teleport or removal. Clear the interpolation history on snapshot installation. Interpolate production bars and cooldowns from host rates and stop them on a pause or a missing update.

**Example.** A move order is accepted at tick 120. The host emits MotionStarted with the unit's current position. At tick 123 a collision stops it. Send MotionStopped with the actual stopping position. The guest discards the unused segment. A subsequent full-state request must show the stationary unit even if the stop event was missed. A stationary, unchanged unit incurs no further motion traffic.

## 6. Full state, reconnect and playback

### 6.1 Full state on demand

Support **Request full state** during a healthy match as well as initial join, stale state, view mismatch, reconnect, browser resume and results. The host UI refreshes its own projection locally. During a match a bot reads only its own current projection. Any connected guest can request their own full view without the creator's approval. The response covers all entitled map cells and entities, including those outside the guest camera. It must be sufficient to rebuild an empty replica without any older event, historical order or simulation code.

| Included in the complete snapshot | Excluded |
| --- | --- |
| Match, setup and rules identifiers, seat, stream, snapshot ID, completed tick T, inclusive base sequence S, roster, speed, game phase, elimination flags and outcome | Resume tokens, external addresses and private lobby details |
| All current friendly and detected entities, public ownership, current motion anchors, remaining effect lifetimes, valid handles and references | Hidden enemies, future routes, AI plans, internal scripts, RNG, private queues and balances of other players |
| Full discovery and sight masks, currently visible and remembered logical terrain changes relative to the local preset, authorized radar state | Fresh terrain changes under fog, raw asset files, graphics and audio |
| Current per-seat economy, available actions, prices, queues, timers, deliveries, last finalized command ID and pending command IDs at T | Old sound cues, camera, cursor, selection, zoom, open panels and other client preferences |

The logical map is reconstructed from the validated local preset plus the complete permitted runtime layer. An empty replica must never display unexplored preset cells. The snapshot is a separate versioned wire type. Do not deserialize a remote payload as a [campaign save](../../src/save.rs).

### 6.2 Snapshot handoff

```text
Guest -> Host  RequestState(requestId, reason, streamId?, lastAppliedSeq?)
Host  -> Guest SnapshotBegin(requestId, snapshotId, streamId, T, S,
                             schema, byteLength, chunkCount, digest)
Host  -> Guest SnapshotChunk(snapshotId, index, bytes)  repeated
Host  -> Guest SnapshotEnd(snapshotId)
Guest -> Host  SnapshotInstalled(snapshotId, S)
Host  -> Guest EventBatch(S+1), EventBatch(S+2), ...
Host  -> Guest CaughtUp(streamId, throughSeq, throughTick)
```

1. Resolve the requester from its connection. At the next completed boundary, seal its outstanding changes through T. Capture an immutable projection and the last sealed sequence S from that same boundary. At tick zero S is zero. An idle stream can advance T without advancing S. Encode outside the simulation loop.
2. Freeze delivery to that guest at the cut. Keep sealing its later events in a bounded buffer. Let already queued earlier batches drain in order. Continue simulation and delivery to everyone else. Retain the last good guest view with a refreshing indicator and disable new orders until caught up.
3. Use a separate temporary replica. Validate the match, seat, stream, schema, setup digest, lengths, chunk indices, references and BLAKE3-256 digest over canonical uncompressed bytes including T and S. Require all chunks. Reject inconsistent duplicates, stale transfers and unknown handles. Never replace the live view on a partial or failed transfer.
4. Atomically install the complete view. Clear stale interpolation and invalid selection, preserve local camera and preferences, reconcile pending orders and acknowledge S. Ignore superseded batches through S. The host sends the contiguous tail from S+1 through a captured high-water mark, then CaughtUp, then live traffic in the same queue. Re-enable input only after reaching that mark. Suppress historical sounds during catch-up.
5. On a missing tail, timeout, failed validation or buffer overflow, cancel the old transfer and retry from a newer completed boundary. Discard late chunks by snapshot ID. After two consecutive failed retries disconnect only the affected guest into recovery. Bound retries and return a visible error on expiry. An incomplete transfer never affects another stream.

**Cutover test.** Seat 1 requests state during combat. After flushing tick 840 its last sequence is 310. While chunks are in flight a tank stops at 311, an enemy disappears at 312 and a factory completes at 313. Install the snapshot through 310 and apply 311–313 once. A duplicate 310 cannot resurrect the enemy. If 312 is unavailable, do not apply 313 alone. Request a fresh cut. Meanwhile seat 2 may be at sequence 91 or refreshing independently. Its stream uses none of seat 1's counters.

### 6.3 Disconnects and recovery

- Send an application heartbeat every 2 seconds carrying host tick, latest sealed sequence and cumulative guest progress as applicable. Detect a closed socket immediately or a silent peer after 6 seconds. A heartbeat advertising a higher sequence is a recovery hint only after earlier delivery has drained. No global simulation barrier is allowed.
- Keep a disconnected active human seat for 60 seconds of host monotonic time. The world advances and already issued orders continue. The seat may be attacked or eliminated. Do not create a bot, accept new commands for the absent player or admit a replacement. If grace expires, apply a single forfeit at the next boundary and evaluate all survivors. Remaining players continue.
- Authenticate Resume with the original match and private seat token. Invalidate the old connection and rotate the token. If the guest retained the exact base view and stream, a contiguous cached tail can restore it. A new process, invalid view, gap beyond retention or explicit full-state request always takes the snapshot path. A browser without a surviving token cannot reclaim the seat. Keep credentials out of URLs and replays.
- Resolve ambiguous orders against the host's finalized and pending IDs. Query a cached outcome when needed. Never automatically replay old local clicks after reconnection. Resume issuing orders from the host-provided next ID. If the match ends during transfer, include the terminal event in the tail or return a terminal snapshot and disable orders permanently.
- Losing the hosting process ends the match unscored. In an online relay outage retain the host's world while attempting to rebind the room. Suspend disconnect forfeits for a confirmed host-to-relay outage and pause online play at a completed boundary. Abort the room if the original owner cannot rebind within 60 seconds. Never elect a guest from a filtered snapshot. LAN play does not depend on the relay.

### 6.4 Local replay and diagnostics

Store a local, seat-specific recording of the initial view, sealed events, host timestamps, terminal result and any replacement snapshots. Add local seek points every 1,000 host ticks without requesting network snapshots. Playback uses the replica and the original seat's fog. Seek from the nearest valid local checkpoint, suppress earlier cues and mark any interval skipped by a refresh. An incomplete recording cannot claim a final winner. Recording can be disabled without changing traffic.

For diagnosis compare the canonical guest view to the host projection at the **same seat, sequence and observation tick**. Normalize motion to its declared segment and exclude local interpolation, pending UI and transient sounds. Compare physical pose error separately at equal sample ticks. A mismatch triggers a refresh of that seat. Never compare two different players' views for equality. Keep aggregate statistics and failure codes, excluding credentials and hidden state.

## 7. Transport, relay and limits

### Connection paths

| Mode | Path | Failure isolation |
| --- | --- | --- |
| Offline LAN | Desktop guest → native host WebSocket listener. Show address and port, accept by host confirmation and stop listening on closure. Discovery is optional. | No Internet, DNS or external account required. Plain WS is restricted to an explicitly chosen trusted LAN or loopback. |
| Internet | Desktop host and each desktop or browser guest establish outgoing WSS connections to a configured relay. Creator shares a short room code. | Separate ordered channel and queue per guest. No player needs an inbound Internet port. A blocked guest must never monopolize the host uplink. |
| Test | In-memory bounded duplex channels with independent delay, duplication, loss injection at application boundaries and disconnects. | Use the production codec and state machines. No socket or game pack required for synthetic fixtures. |

The relay binds a creator connection and up to two guest routes. Maintain the current advertised free human capacity as the host adds or removes a bot. A pending join reserves no gameplay rights until the host grants a seat at the matching revision. Never broadcast private snapshots or events to the room. Only the host can send state or outcome messages. Reject guest-to-guest routing, spoofed sender IDs and control messages from the wrong endpoint. Use fair output scheduling and per-route backpressure even when multiplexing a physical connection.

### Protocol v1

Use ordered binary WebSocket messages. Encode fixed-width integers little-endian, explicit numeric tags, bounded length-prefixed lists and UTF-8 strings. Carry 64-bit IDs as bytes across the JavaScript bridge. No native enum layout, floating-point positions or platform-sized lengths. Define a shared registry and native/WASM byte fixtures before socket integration.

| Phase | Messages and required checks |
| --- | --- |
| Admission | `Hello(protocol, viewSchema, rules, catalogDigest, displayName)`, `CreateRoom`, `Join`, `SeatGranted`, `Reject`. Compare versioned logical catalog and map identifiers. Validate local resources. Do not exchange manifests containing paths. |
| Lobby | `RoomState(revision, seats, map, settings, ready)`, `ChooseHouse`, `Ready`, host-only `Configure`, `AddBot`, `RemoveBot`, `Start`. Bind each action to a revision. |
| Loading | `Prepare(matchId, rules, roster, presetId, presetDigest, speed, setupDigest)`, initial full snapshot for each guest, `SnapshotInstalled`, `Countdown`, `Go`. Generate the simulation seed privately at the host. |
| Play | `Order`, `OrderResult`, `EventBatch`, `Progress`, `Ping`, `Pong`. Use one command namespace per seat and a separate event namespace per receiving seat. |
| Recovery | `Resume`, `ResumeAccepted`, `RequestState`, snapshot messages in section 6, `SnapshotCancelled`, `CaughtUp`. Limit requests per seat and coalesce simultaneous manual requests. |
| End | Terminal state event, `Leave`, `Rematch`, `Abort(reason)`. Return a terminal snapshot on demand while the results room exists. |

Use a header with protocol version `u16`, tag `u8`, room ID `u64` and match ID `u64`. Reserve zero for unassigned IDs. Use `u64` for command IDs, streams, ticks, snapshots and sequences. Validate direction, connection epoch, phase, IDs and sizes before dispatch. Reject unsupported versions, malformed lengths, trailing bytes and cross-match data. Provide localized codes for room full, duplicate house, stale revision, asset mismatch, rejected order, refresh, timeout and termination.

### Initial operating limits and measurements

| Resource | Starting limit or qualification |
| --- | --- |
| Admission | Unique random eight-character code from a 32-character alphabet. Issue separate unpredictable 128-bit host and guest resume tokens. Rate-limit joins. Restrict browser origins. Keep tokens, room codes and payloads out of logs. |
| Requests | Reassembled guest message ≤16 KiB, 128 subjects per order, 32 products per purchase, 32 bytes per name. Bound the input queue to 128 orders per seat. Limit guest messages to 64/s with a burst of 128. Reject excess before enqueueing. |
| Events | Host messages ≤64 KiB including headers. If a logical update cannot fit a batch, replace that guest's baseline with a snapshot. Never send a partial transaction. One pending refresh per seat. Allow one manual refresh every 5 seconds and indicate retry time. |
| Recovery | Snapshot ≤4 MiB decoded, chunks ≤32 KiB, one transfer in flight per guest, 15 seconds per transfer. Pace chunk submission. Cap unsent socket output at 1 MiB per route. Retain at most 4 MiB or 30 seconds of sealed history per guest, whichever expires first. On overflow use a newer snapshot. |
| Service | Standalone configurable relay, no game files, idle lobby expiry 10 minutes, results retention 2 minutes. Document bind address, WSS termination, endpoint selection, room limits, drain and shutdown. Measure queue peaks, traffic per direction, refresh reasons, rejected orders and reconnect time. |

**Bandwidth test.** Compare event bytes against a reference that sends the same full permitted view 25 times/s. Run idle, base building and crowded combat traces for duels and three-house matches. Report actual encoded payload and transport bytes separately, including control traffic, refreshes and retransmission where measurable. In a stationary fixture with no state changes, expect zero gameplay batches. Require at least 80% fewer gameplay payload bytes than the reference over a 10-minute mixed fixture including one manual snapshot. Verify this target with measurements before release.

With two guests, host outbound state traffic is the **sum of both filtered streams**. For example, 6 KiB/s and 9 KiB/s require 15 KiB/s of host payload and 15 KiB/s each of relay ingress and egress before overhead and orders. With one guest and a bot, only the human stream traverses the network. Confirm that refreshing one guest leaves the other stream live.

## 8. Delivery plan and acceptance

### Milestones

| Step | Reviewable result | Exit test |
| --- | --- | --- |
| 01 | Read-only seat view, reference projection and replica harness | Render an authored scene from an empty replica plus a snapshot and subsequent events. Guest paths require no live simulation. Verify the same adapter on the host. |
| 02 | Network rules and independent houses | Preserve solo 17/49 and campaign saves. Verify network 49 for all houses. Resolve per-house economy, contacts, placement, limits, targeting and simultaneous outcomes on both layouts. |
| 03 | Host command pipeline and event encoder | Run one host and two in-memory guests through commands, movement, fog, capture and combat. Compare each materialized replica to its filtered reference. Record duplicate-order and visibility tests. |
| 04 | Full-state refresh and reconnect | Request refresh at every tick boundary in a short fixture. Exercise chunk corruption, duplicate batches, overflow, missed terminal events and concurrent transfers. Recover each guest independently. |
| 05 | LAN rooms and optional bot | Run on an offline LAN. Confirm all three starting rosters, host-only bot controls, three-way host elimination, rematch and guest departure. No fourth seat can be created. |
| 06 | Self-hostable relay and Internet rooms | Complete a three-house match across separate networks with outgoing WSS only. Repeat with a bot. Test room isolation, relay loss, two guest routes, uplink contention and bounded queues. |
| 07 | Cross-play, replay and release | One desktop host with native and WASM guests together. Validate packaging, independent player views, tab suspension, seek and recovery. Publish measured results, player instructions and relay operating instructions. |

### Mandatory test matrix

| Case | Stimulus and expected result |
| --- | --- |
| Roster authority | Race the second guest join against Add bot at the same revision. Exactly one can succeed. Reject guest add/remove, duplicate houses, a second bot, bot insertion after Go and a fourth participant. Verify removing the bot frees a seat and clears readiness. A two-human room starts without a bot. |
| Three-way gameplay | Exercise every assignment of the three houses to host and two other seats. Repeat with each house as bot. Destroy two bases on one tick, then all three in another fixture. Test a recoverable MCV, simultaneous surrender, a bot victory and a first-eliminated host. The final result fires once. |
| Bot fairness | From a fresh start verify harvesting, power recovery, independent building placement, a produced force and an attack after discovery. Alter an unseen enemy's location while keeping the bot's view and random stream fixed. Its chosen orders must remain unchanged. No human house becomes automated after contact or connection loss. |
| View isolation | Place an enemy in A's sight but outside B's. Examine decoded events, snapshots, command errors, radar, audio and replays. Hide, destroy and reacquire contacts. No hidden coordinates, identifiers or fresh unexplored terrain may leak. |
| State reconstruction | Compare a clean snapshot, an event-updated view and the corresponding host projection for each seat at a common boundary. Exercise no changes for 500 ticks, motion interruption, same-tick create/remove, simultaneous production and a blind refresh with an empty replica. No duplicate audio, resource debit or missing live object. |
| Recovery | Disconnect before execution, after execution before receipt, halfway through a snapshot, during a match-ending event and beyond grace. Refresh two guests at different cuts. A reconnect never replays a purchase or grants a different seat. A single guest timeout cannot abort a healthy match between the other two. |
| Host independence | Repeat the same timed host inputs and seed with different host cameras, music, menus, resolutions and render rates. Compare orders, RNG draws, arrivals and outcomes. Remote frame rate and a stalled guest cannot change tick execution. |
| Protocol resilience | Reject invalid counts, references, mismatched versions, forged control messages, cross-room data, expired tokens and stale match IDs. Test 64-bit values above 2³² on native and WASM. Replay malformed or truncated recordings safely. |
| Load and latency | Run 30-minute sessions at 5, 80 and 180 ms RTT with up to 30 ms jitter, 0%, 1% and 3% link loss and a 2-second stall. Suspend a browser for 15 seconds. Report order-to-result p50/p95, pose error, tick time, guest frame gaps, bytes, queue peak and refresh latency. Require bounded memory, no duplicate orders and continued play for an unaffected guest. |

Use the existing [test entry points](../../README.md) and [replay suite](../../src/world/scheduler/replay_tests.rs) to protect the campaign during implementation.

```sh
cargo test --locked -p openburseg --lib scheduler::replay_tests
cargo test --locked -p openburseg --lib world::scripts
cargo test --locked -p openburseg --lib
```

Add reproducible protocol, bot, replica, LAN, relay and WASM tests as their targets land. Keep public tests independent of private data. Record hardware, build, fixture and endpoint topology. Target p95 host simulation plus projection below 20 ms at normal speed and 16 ms at fast speed under three-seat load. Require no accumulating backlog. Qualify each speed and platform separately.

**Scope and rollback.** This design targets private matches. A host knows the whole world and can manipulate its own process. Remote players experience additional input delay. There is no ranked integrity guarantee, host migration, guest takeover, live spectator mode or new participant joining after Go. A dedicated server could later reuse the authority and view interfaces. Allow the network menu and relay to be disabled independently. Offline campaigns must boot without networking. Any single-player replay drift blocks release. Restore the original path instead of regenerating expectations.
