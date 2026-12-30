# Refactoring 07 — Shared battlefield decisions

**Status** — Proposed implementation plan. This document specifies future work.
The [previous results](refactoring-06-results.md) describe the starting point.
They are not evidence that a future stage has passed.

## Objective and boundaries

For equivalent knowledge, controller, state and action at the same tick,
campaign input, a human seat and a bot should reach the same gameplay
decision. A preview may go stale. Only the simulation can commit an action.
Each decision should have one implementation and a test that reaches it
through the actual callers.

The [mission scheduler](../../src/world/scheduler/frame.rs), [order commitment](../../src/world/control/commit.rs),
production, placement, combat and delivery already share substantial code.
Keep this engine and its call order. Concentrate on the remaining decisions
around it.

| Track | Current seam | Required end state | Stages |
| --- | --- | --- | --- |
| Commands | Campaign input, seat preview and host validation interpret overlapping actions | One decision per action, with explicit actor, knowledge and ordered effects | 01–02 |
| Starport | Campaign single purchase and network checkout have different arithmetic and settlement | Shared admission facts and allocation, explicit payment and failure semantics | 03 |
| Session rules | Local checks for skirmish state inside mechanics | Named decisions at the boundary that owns each difference | 04–05 |
| Battlefield presentation | SeatScene reconstructs a World for queries and drawing | Shared read-only queries backed by live or disclosed facts | 06–07 |

Stage 00 establishes the evidence. Stage 08 qualifies the integrated result.
Implement in numeric order, with a separate local commit for each passing
stage. Split a large stage into independently checked commits when needed.
Run the **entire per-stage gate** for every such commit.

### Fixed references

| Input | Commit | Purpose |
| --- | --- | --- |
| Local main | `624b6e8c4bd61e074b9f931b92686a12610956e1` | Campaign behavior, saves, sound commands and logical pixels |
| Network after refactoring 06 | `d899a386ed3d17a2146aa85b35b98a3da4f7bf1a` | Seat behavior, protocol, disclosures, performance and menu |
| Current stage | Exact candidate tree, then its commit | Compare independently to both references and the previous passing stage |

Resolve the pins locally before starting. Record current branch tips separately.
A moving branch or the last successful candidate cannot replace either pin.
If local main has advanced, also compare to its recorded tip and explain any
difference already present between the two main revisions before proceeding.

Preserve the [campaign comparison boundary](refactoring-06.md#s1--preserve-the-current-main-menu).
Keep the current Multiplayer entry and menu navigation. Include every
in-mission menu, interrupted pass and return transition. Keep OBS1 and OBS2
bytes and legacy read precedence, protocol version 2, gameplay rules 10 and
schema 4. This is a behavior-preserving refactor. No new verbs, network story
progression, dependencies, transport changes or extra disclosed fields are
planned. A necessary compatibility change or an unexplained baseline defect
requires a reproducer and a separate decision before changing the contract.

### Ownership

| Owner | May decide | Must leave to another owner |
| --- | --- | --- |
| Campaign controls | Input timing, focus, repeat latch, modal state and local feedback timing | Shared gameplay legality and mutations |
| Seat UI and bot | Desired action using only the current PlayerWorldView and local preferences | Hidden targets, final price, authoritative success |
| Host adapter | Authenticated seat, command sequence, handle lifetime, current entitlement and transaction boundary | Product formulas, tactical choice and actor mutation rules |
| World and MissionSimulation | Legality, ordered effects, RNG, actor visits, costs and settlement | Packet identity, cursor state and result replay |
| Projection and presentation | Disclosure, identity remapping, rendering and delivery of entitled cues | Reconstructing undisclosed state or advancing simulation |

The shared layer takes domain values. Keep packets, connection IDs and
receipts at the edges. Use small typed inputs and existing World methods.
Avoid cloning a second simulation for preview, changing mission.house
temporarily, or introducing a general event framework.

## Delivery sequence

Every stage below has a focused acceptance test **in addition to** the
[common gate](#per-stage-gate). Preserve earlier tests as the suite grows.
The proposed type and test names describe responsibilities, not a required API.

### 00 — Establish two independent baselines

1. Run the [existing runner](../../tools/campaign_parity/run.py) on the
   network pin against main. Verify the old negative controls detect a
   dropped command and an extra random draw. Check that enabling observation
   leaves the uninstrumented authored replay unchanged.
2. The existing runner's `NETWORK` constant and [load comparison](../../tools/campaign_parity/load.py)
   refer to `5035cd4`, before refactoring 06. Preserve that historical
   reproduction path. Add an explicit network-reference argument or a
   distinct runner for this plan. Make the selected SHA visible in output.
   Neither `--reviewed` nor `--before-fix` is a passing gate for this work.
3. Add a deterministic two-build seat comparison using disposable sources
   and the same authored setup, seed, tick clock and semantic command stream.
   Exercise [Authority::step](../../src/network/authority.rs), actual packet
   encode/decode and replica installation. Compare host truth separately
   from each seat's authorized observations. Keep stable fixture identities
   for comparing actors, and verify the actual handle lifecycle separately.
4. Extend the [full-roster fixture](../../tools/campaign_parity/load.rs)
   to set both the room speed and the simulated tick interval together.
   The existing fixture advances by 16 ms. Exercise fast at 16 ms and
   normal at 20 ms on both builds. Count missed intervals separately
   from rejected commands and record the completed passes for each seat.
5. Record the baseline case manifest, observation counts, runner revisions,
   profiles and load measurements. Make empty filters, missing traces and
   missing required assets explicit failures. Add a negative control that
   changes one receipt bit and another that leaks a hidden marker.

**Exit** — Reproduce the existing native and Chromium coverage, including
the silent missing-row Starport case. Two identical seat runs agree. The
new controls fail at the deliberately changed observation. Publish the
exact new invocations for use at stages 01–08 before moving gameplay code.

### 01 — Resolve unit commands and group clicks once

Start from [contextual_command](../../src/world/control/input.rs),
[MouseGroup](../../src/world/control/group.rs), [SeatScene::click_with_policy](../../src/world/control/seat.rs)
and [issue_unit](../../src/world/skirmish/execute.rs).

- Separate pure classification from ordered side effects. Distinguish a
  coordinate, a disclosed actor, self, a permitted friendly structure and
  a rejected stale reference. Represent Move, AttackGround, Attack, Harvest,
  entry, Guard, Stop, Return and special actions explicitly where their
  effects differ. Reuse ResolvedOrder and commit_order where equivalent.
- Keep the campaign's packed neighbor order, class gate and FIELD priority.
  Seat scanning only sees disclosed markers. A supplied handle is final.
  Revalidate it at execution. Never substitute today's occupant or resolve
  a blind coordinate through [inline assignment](../../src/world/host/orders.rs).
- Use the same entry and friendly-fire decision for cursor and click.
  Resolve each member in selection order against state after earlier members.
  Keep the wire permutation, canonical result positions and rotating seat
  priority. Test whether focus changes affect mixed-group snapping.
- Preserve the ordering of acknowledgment, arming, carrier suppression,
  route clearing and script dispatch. A suppressed campaign confirmation
  can retain earlier effects. A rejected network transaction must preserve
  its pre-command gameplay state and RNG. Keep independent successful siblings.

**Exit** — Compare both permutations of tank plus harvester and two repair
entrants. A free reservation may be replaced before occupancy. Verify links,
focus, recall and untouched blocked units. Cover both protection settings,
air targets, self-click and cancel, unseen spice, a hidden nearer unit,
a replaced handle and a row edge. Compare target identity, path, orders,
cargo, damage, effect expiry, RNG and cues through completion. Feed the
same permitted intent through [bot submission](../../src/network/bot.rs).

### 02 — Share facility decisions and result semantics

Route the [ordinary grid and status](../../src/world/control.rs), campaign
confirmation, seat panel and host through the same product and action
decisions. Include repeat, new production, upgrade, repair, cancellation,
placement and palace targeting. Keep signed menu card numbers in the UI.
Keep [construction predicates](../../src/world/construction/status.rs)
and [live prerequisites](../../src/world/construction/catalog.rs) authoritative.

- Carry the selected product separately from a retained repeat. Preserve
  the published gate, concrete and wall exemptions, repair and upgrade
  guards. Recheck current choice, owner, capacity and job at execution.
  Avoid replacing a busy job on repeat. Preserve normal replacement semantics.
- Give preview and commit the same eligibility inputs where knowledge
  permits. Distinguish unavailable, actionable and awaiting confirmation.
  Preserve repair installments, failed placement retaining the yard,
  refinery home assignment and palace cooldown. Keep Sell, Hold and Resume
  available only to the existing network adapter.
- Produce one logical outcome. Keep success, refusal and silent outcomes
  distinct. Determine which caller plays each cue before deleting any
  existing path. An acknowledgment must not duplicate a replicated cue.

**Exit** — Exercise all houses as host and guest. Lose the last prerequisite,
fill quota, change the retained choice and destroy a producer between
preview and execution. Verify exact balances, installments, refund, power,
ready marker, footprint, spawned actor and cue order. Compare sale with
cancellation, and cover an absent menu choice, zero-credit repair, full
aircraft pool and one successful and rejected special weapon.

### 03 — Factor Starport admission without changing settlement

Use [starport_purchase, checkout and starport_order_batch_inner](../../src/world/starport.rs)
and [World::purchase](../../src/world/skirmish/execute.rs). Extract pure row
facts and a domain quote independent of network Market. Keep a single
allocation path. Preserve the following differences explicitly.

| Decision | Campaign | Network |
| --- | --- | --- |
| Admission | BUILD restriction, then row lookup, then flight and availability. A missing unrestricted row is silent. | Current facility, matching revision, canonical quantities, aggregate stock, balance, house quota and aircraft preflight |
| Arithmetic | Preserve signed stock, price casts, comparison order and wrapping debit | Validate the whole bounded batch at the quoted prices before debit |
| Short allocation | Preserve row writeback, per-item refund and retry behavior | Restore credits, stock, quota, cargo links, RNG and revision atomically |
| Completion | Keep campaign menu timing and cue sequence | Bind purchase to command ID and facility handle. Apply one result to a still-open matching panel. |

Keep preferred ports, frigate blocking and delivery counters scoped to the
right house. Drain [ordered results](../../src/network/orders.rs) at the
[match UI](../../src/bin/multiplayer/rooms.rs). Rejection refreshes an open
panel and emits 47 once. Acceptance closes it and emits 38 once. Replayed
receipts and dismissed panels must not recreate feedback.

**Exit** — Rerun all eight restriction/row/flight combinations. Add signed
boundary prices, zero stock, exact funds, invalid quantity, the last aircraft
slot, partial allocation failure and a destroyed port. Race two seats for
one item, unload two houses concurrently, then deliver purchase and partial
group receipts in both orders, across reconnect and at the pending window
limit. Check the complete before/after state and both seats' disclosures.

### 04 — Bind controller, economy and observation policy

Build on [Schedule](../../src/world/scheduler.rs) and
[session construction](../../src/world/scheduler/session.rs). Inventory
remaining mode checks by decision, caller, mutable state and test. Move a
branch only when the two behavior paths and the owner of the difference
are known.

- Keep the effective actor controller, selected UNIT register, relation
  orientation and script budget independent. Preserve solo Ordos acquisition,
  temporary capture, permanent census, expiry, reverse roster ties, aircraft
  exposure and [turret defense](../../src/world/construction/defense.rs).
- Share the relevant observation query across [target scoring](../../src/world/combat/targeting.rs),
  [visibility](../../src/world/visibility.rs) and [allegiance](../../src/world/allegiance.rs).
  Campaign history and seat sight are distinct inputs. Preserve the
  difference between an automatic defense decision and client disclosure.
- Audit credit floors in [refinery deposits](../../src/world/refinery.rs)
  and [HOUSE caps](../../src/world/economy.rs). Keep their original update
  times. Retain current-owner versus all-active iteration, input interruption,
  campaign automation and host elimination. Bind immutable choices once.
  Read live balances, diplomacy, ownership and sight at use time.

**Exit** — Compare 17 versus 49 UNIT budgets and the flag override, BUILD 3
and TEAM 1. Swap seats, capture and release, lose sight and expire control.
Test equal positive and all-zero scores, surrender, simultaneous elimination,
overflow and deposit across a cap change. Restore a campaign save after a
network session and verify that no policy or mutable match state survives.

### 05 — Isolate spatial and feedback differences

Move viewport and physical-boundary decisions out of shared loops in
[spawn selection](../../src/world/transport/spawn.rs), [palace actions](../../src/world/palace.rs)
and [impacts](../../src/world/combat/damage/impact.rs). Separate logical
events from delivery in [effects](../../src/world/combat/effect.rs),
[structure damage](../../src/world/combat/damage/structure.rs) and
[building animations](../../src/world/construction/animation.rs).

- Preserve the campaign viewport exclusions, edge retries, material lookup
  and random draw order. Preserve the host's camera-independent spawn
  origin, physical bounds, nonmodal missile and separate cosmetic RNG.
- Resolve Fremen targets from authorized registration facts. Keep FIELD,
  retained BUILD, known-empty fallback, zero index and blind cell distinct.
- Deliver owner, witness and local feedback at the same existing boundaries.
  Keep impact, shake, radar and sound ordering. Do not expose a hidden death
  by emitting a filtered animation with unfiltered audio.

**Exit** — Run opposite cameras on identical host seeds, corner and off-map
impacts, blocked spawn retry, carrier contention, full pool and all palace
target classes. Check exact simulation RNG independently of cosmetic RNG.
Compare visible versus hidden damage and reconnect during an effect.
Document every remaining mode branch in migrated paths and its test.

### 06 — Introduce read-only battlefield queries

Inventory the data consumed by [HUD and panel rendering](../../src/presentation/live.rs),
[product grids](../../src/presentation/live/assets.rs), cursor, selection,
placement preview, radar and markers. Introduce narrow read interfaces by
consumer. First implement them over the campaign World and run old and new
queries side by side in tests.

- Return facts such as a visible contact, disclosed tile, production status,
  marker, legal card or known capacity. Represent unknown separately from
  empty, false or zero. Avoid giving a renderer a mutable simulation or
  requiring a full cloned roster for one query.
- Distinguish authoritative facts from local animation, cursor, focus,
  pending purchase, camera and panel state. Document source, lifetime,
  visibility and invalidation for each cached value.
- Keep the existing renderer, palette and publication clocks. Pure queries
  must consume no RNG, emit no sounds and change no selection or marker.

**Exit** — Compare old and new campaign queries at the same published frame
for every panel family, damaged and busy buildings, blinking markers,
placement edges, fog transitions and selection loss. Verify exact logical
pixels and audio before removing each old reader. Repeated queries must
leave the state byte-identical.

### 07 — Migrate the seat display to disclosed facts

Implement the same queries over [PlayerWorldView](../../src/network/view.rs)
and [Projection](../../src/network/projection.rs) outputs. Only the host
may read the authoritative World. Replace [SeatScene](../../src/world/control/seat.rs)
decision reads in this order — product cards and HUD, cursor and group
selection, placement, radar and visual markers. Update the
[seat presenter](../../src/bin/host/seat.rs) with each consumer.

Use handles across frames and scope indices to one roster. Invalidate on
removal, loss of sight, capture, snapshot replacement or match change.
Preserve surviving focus, recall and pending state by identity. Never infer
a missing prerequisite from a partial roster. Use the disclosed upgrade flag for display
until refreshed. The host still checks live prerequisites. If drawing still needs a compatibility
World, isolate it behind a rendering-only adapter, list its remaining readers
and prohibit gameplay decisions, scheduler calls and hidden-state lookups there.

**Exit** — Compare the old and new seat readers on the same snapshot and
delta stream. Two worlds differing solely in undisclosed contents must
produce equal entitled views, cursor, HUD, radar, pixels, audio and receipts
until disclosure, with public aggregate facts held equal. Verify stale
handle reuse, compaction, capture, reconnect, replay and dismissed panels.
Measure rebuild frequency and cost under the stage 00 workload. Remove
superseded query paths and test-only dual reads from production builds.

### 08 — Integrated qualification and review

Run all previous cases together from a clean candidate with freshly built
references. Repeat the full campaign save → network match → reload sequence.
Exercise all house assignments, two and three seats, bot participation,
rotating priority, duplicate commands, reconnect and replay. Repeat the
full-quota release workload with 60 units, three issuers and both speeds.
Compare completed passes and per-seat receipts as well as timing.

Publish `docs/specs/refactoring-07-results.md` with the stage ledger,
rule-to-caller table, before/after branch inventory, remaining render-only
dependencies, explicit exceptions, measurements and residual gaps. Link
each claim to a test and a commit. Do not count unexecuted cases as passes.

## Per-stage gate

Run from the repository root after **each** stage 00–08 and every smaller
implementation commit. Run identical authored and stock inputs on the same
platform and profile. Keep both references read-only. Use the existing
[ROM-free practice](../../LEGAL.md) for all committed fixtures and evidence.

```sh
git rev-parse main
git rev-parse --verify '624b6e8c4bd61e074b9f931b92686a12610956e1^{commit}'
git rev-parse --verify 'd899a386ed3d17a2146aa85b35b98a3da4f7bf1a^{commit}'
python3 -B tools/provenance.py public
cargo test --locked -p openburseg --lib scheduler::replay_tests
cargo test --locked -p openburseg --lib world::network_tests
cargo test --locked -p openburseg --lib world::network_tests -- --include-ignored
cargo test --locked --workspace
cargo check --locked -p openburseg --features graphical --bin openburseg
python3 -B tools/campaign_parity/run.py --stock --host --browser --wire
git diff --check
git diff --cached --check
```

Run the paired seat command introduced in stage 00 and the stage-specific
cases as part of the same gate. At stage 00 run these checks after adding
the observers and before accepting the baseline. Check the runner's
reported main SHA against the pinned value. The git commands above verify
object availability only.
Record real test counts. A successful process with zero selected tests,
a missing browser, unavailable stock inputs or a truncated trace leaves
the gate incomplete. Never regenerate baselines from the candidate.

1. **Campaign against main.** Require zero differences. The starting
   manifest contains 1,456 native comparison files, ten native host cases,
   two 120-tick authored starts and eight opening ticks for each of 27
   stock missions. Chromium compares 120 authored and 216 stock ticks and
   checks order vectors. Preserve coverage by case identity, not count alone.
   Check actor visits, retries, clocks, RNG, orders, scripts, admissions,
   terrain, input, camera, palette, pixels, sound order and save bytes.
   Include pause, speed changes, panel suspension, victory, defeat, branching,
   credits and checkpoint recovery. Native host transitions and browser
   scenario probes have different coverage. State which ran.
2. **Seats against the network pin.** Compare accepted and rejected orders
   at their tick and after subsequent visits through completion. Compare
   authoritative outcomes, observable fields per seat, ordered cues and
   receipts independently. Require zero unexplained differences. Repeat
   with a duplicate delivery and after replacing a replica snapshot.
3. **Shared mechanics across modes.** Align ownership, tech, timers, RNG,
   visibility and logical viewport. Compare only equivalent actions.
   Exercise success, rejection and a boundary case per migrated rule.
   Use the [documented exceptions](refactoring-06.md#network-only-exceptions)
   only for the precise decision they cover. After a legitimate budget
   split restart from an aligned checkpoint for the next comparison.
4. **Performance.** Run the stage 00 pinned load comparison at baseline,
   after changes to hot paths and at final integration. Alternate six
   release runs after builds settle. Use 60 warm-up and 600 measured ticks,
   one command per seat per tick. Require all 660 ticks and 660 receipts
   per seat per run, sustained mean below 16 ms at fast speed and 20 ms at
   normal speed. Record mean, p95, peak and missed intervals. Investigate
   repeated slowdowns against the same machine's baseline. At stages 00,
   07 and 08 also run the existing accelerated profiles.

```sh
cargo test --locked --release -p openburseg --lib network::qualification:: -- --ignored --nocapture --test-threads=1
```

### Failure handling and evidence

Stop at the first mismatch. Save a minimal authored reproducer and report
the command, reference and candidate SHAs, seed, input index, tick, phase,
actor or seat, field and expected/actual values. Distinguish a broken probe
from a behavior change by replaying both pins. Fix the current change or
isolate it from the passing sequence. Retain the regression test and rerun
the full gate before continuing. Missing evidence blocks advancement.
Do not suppress a mismatch by loosening equality, changing historical
fixtures or removing an assertion.

For each stage record its commit, touched callers, removed duplicate rule,
permitted policy difference, focused tests, command results, observation
counts and first divergence or zero differences. Record only identifiers
and summaries in git. Keep local assets, saves, dumps and timing traces
outside tracked paths.
