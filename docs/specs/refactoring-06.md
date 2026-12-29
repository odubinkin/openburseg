# Refactoring 06 — One set of battlefield rules

Proposed engineering specification. The single-player oracle is local `main` at
`624b6e8c4bd61e074b9f931b92686a12610956e1`. The implementation reviewed is
`network` at `5035cd41542e0185f25a0caf2d7725319dff4e3e`, 117 commits ahead.
Keep both inputs pinned throughout migration.

## Scope and priority

For the same house, knowledge, world state, random stream and accepted action
at the same simulation boundary, produce the campaign result for every seat.
Preserve single-player behavior even where a historical quirk looks accidental.
Resolve a conflict by adapting the network caller. Never disclose hidden
information to obtain parity.

“Network campaign” means the playable network battlefield described in
[network.md](network.md). Its current session is a skirmish. Campaign map
progression, passwords, cooperative story missions and new network save formats
are outside this refactor. Keep [order and audio requirements](multiplayer-orders-and-audio.md)
and the [parity scenarios](multiplayer-parity.md) as regression cases. Their
historical gap lists alone do not establish current failures.

## Evidence and decisions

| Current path | Refactoring decision and failure to test |
| --- | --- |
| [Authority::step](../../src/network/authority.rs) rotates the first seat, executes queued commands, advances once and publishes per-seat observations. [Host::step](../../src/world/skirmish.rs) already advances MissionSimulation, then handles market expiry, elimination and sight. | Keep one simulation. Preserve this ordering, including simultaneous purchases, surrender and the last visible tick. No client prediction of gameplay or second simulation for replays. |
| [World::issue_unit](../../src/world/skirmish/execute.rs) already delegates clicks to [Control::contextual_command](../../src/world/control/input.rs) using a temporary Control. Explicit attack, deploy and cancellation still have separate checks. | Extract the per-subject decision below Control. Compare explicit and contextual paths where their meanings coincide. Test persistent arming across two commands, target loss, mixed groups and partial rejection. |
| [Target scoring](../../src/world/combat/targeting.rs) branches on skirmish for exposure and zero scores. [Visibility](../../src/world/visibility.rs) also drives campaign automation. | Separate who can observe from how a legal target is ranked. Characterize equal scores, zero scores, airborne targets, contact loss and capture before merging branches. Do not enable campaign AI by revealing a tile for a seat. |
| [Network purchase and sale](../../src/world/skirmish/execute.rs) check quotes, debit credits or compute a refund. [Starport](../../src/world/starport.rs) already shares starport_order_batch_inner with submit_market_orders, which writes remaining counts back into panel rows. | Share admission, pricing arithmetic, settlement and delivery. Preserve campaign panel reservation timing and residual counts. Test a failed batch after debit, simultaneous last-stock requests and two independent frigates. Audit Sell separately before treating its half-cost refund as a campaign rule. |
| [Frame processing](../../src/world/scheduler/frame.rs) branches for outcome, input interruption, AI production and credit caps. [UNIT dispatch](../../src/world/host.rs) changes both selected house and long_budget. | Move decisions to named session operations. Test credit overflow for every active house. Vary the script house register independently of the budget to catch seat-zero bias. |
| [Network parity tests](../../src/world/network_tests/parity.rs) include installments, refinery dispatch, fog, voices and seat swaps. The [120-tick replay harness](../../src/world/scheduler/replay_tests.rs) uses an [authored baseline](../../tests/fixtures/mission-replay-v1.tsv) unchanged from main. | Reuse these tests. A passing host assertion cannot establish main compatibility. Compare independent runs as described below. |

These are static observations and investigation targets. A difference in
control flow alone is insufficient evidence of a gameplay defect.

## Allowed differences

| Boundary | Single player | Network |
| --- | --- | --- |
| Time and input | Preserve pause, modal suspension, interrupted frame cursor, retries and elapsed clocks. | Panels and local menus never stall the host. Apply commands at the authoritative tick and revalidate stale previews. |
| Script work | Preserve [PassPolicy](../../src/world/scripts.rs). UNIT gets 49 inside the logical 11 × 8 viewport or with flag 0x800, otherwise 17. | UNIT gets 49 regardless of camera, owner, fog, bot or flag. Both modes keep BUILD 3 and TEAM 1. Equal limits do not imply equal instructions consumed. |
| Perspective | Mission house, campaign diplomacy, shroud and automation. | Use the acting house for manual control and the observing seat for disclosure. Retain roster diplomacy, independent sight, budgets for each house's economy and authorized bot input. |
| Scenario | Preserve mission starts, reinforcements, ending, ceremony, save/load and progression. | Keep authored starts, roster, surrender, elimination and draw. No campaign progression writes. |
| Delivery | Preserve input, audio and publication timing from main. | Transport latency, receipts, visibility filtering and local cosmetic timing may differ. Match semantic cues once delivered to an entitled observer. |

Do not use a blanket multiplayer exemption. For any additional difference
record a minimal failing pair, justification, owner and regression test before
acceptance. Keep existing network-only verbs isolated pending a product decision
if no campaign equivalent exists. Do not expose them in single player.

## Implementation contract

1. **Keep session decisions narrow.** Bind immutable rules at construction.
   Use existing World and MissionSimulation ownership. Pass explicit acting
   house, controller and observation context where needed. Keep mutable roster,
   market and sight state per session. Separate budget selection from script
   register selection. No global mode, socket detection or temporary swapping
   of mission.house. Derive campaign policy on restore without changing save bytes.
2. **Normalize input once.** Local input retains selection, cursor, repeats and
   panel state. The network adapter authenticates the issuer, resolves projected
   handles and checks current entitlement. Pass a typed action with subject and
   either a known entity or a cell to the shared resolver. A blind cell must
   stay a cell even when occupied. Never convert a stale handle to a fresh
   occupant. Bots use the same authorized entry point as human seats.
3. **Commit rules once.** Start with one action family at a time. Reuse existing
   world functions for legality, target choice, costs, timers and mutations.
   Previews query the same predicates without consuming RNG. Revalidate on
   commit. Preserve the existing transaction boundary per subject and order of
   group members. Reject an invalid network subject without changing gameplay,
   emitting success cues or consuming RNG. Keep successful siblings. Settle
   an atomic network purchase entirely or roll it back, including quota, stock,
   revision and RNG. Do not impose that batch policy on the campaign panel.
4. **Separate effects from delivery.** Produce logical outcomes and cues at
   their existing simulation boundaries. Adapt them to campaign presentation
   or [seat projection](../../src/network/projection.rs). Keep wire types,
   receipts, handle lifetimes and redaction outside gameplay decisions. Reuse
   HUD, radar and cursor predicates over read-only views. A reconnect must
   restore persistent state without repeating transient sounds or shake.
5. **Remove superseded paths in each change.** Maintain a review table for
   each migrated verb listing both callers, the single rule implementation,
   allowed policy hook and paired test. Reject copied formulas, parallel
   condition trees and new mode checks in migrated mechanics. Keep simple
   adapters where inputs genuinely differ. Avoid a new framework or a fork
   of the campaign engine.

## Verification design

### A. Protect main before moving code

Run the pinned reference and candidate separately with identical authored
inputs, seed, clock, logical viewport, command schedule and build profile.
Use a test-only observer if needed on the reference side. Verify observation
itself leaves the existing replay unchanged. Compare main against the reviewed
network branch first. Record and fix any pre-existing single-player divergence
in a separate small change before extracting that subsystem. Never regenerate
the oracle from the candidate.

At every pass boundary compare progress, retries, actor visit order, clocks,
RNG state, units, buildings, admissions, script contexts, terrain, contact
order, effects, requested and committed input, sound order, camera, palette,
publication and synthetic pixels. Report the first tick, phase, actor, field,
expected and actual value with seed and input index. Require zero unexplained
differences and zero single-player exceptions. Keep negative controls for a
dropped command and an extra random draw.

Extend beyond the short replay with direct mission start, campaign entry,
pause/resume mid-pass, speed changes, panel cancel/confirm, offscreen units,
reinforcement, victory and defeat. Load main saves locally, compare the next
passes to main, then play a network match and reload the same save. Exercise
in-memory suspended frames separately. Test synthetic save round trips in CI.
Keep stock saves and rendered output local.

### B. Compare one mechanic at a time

Build equivalent synthetic micro-worlds through both adapters. Freeze unrelated
actors and align tech, ownership, visibility, timers and RNG. Compare at the
accepted tick before advancing, then after each relevant visit through completion.
For long runs use an in-view campaign unit to align budgets. Test the offscreen
exception separately. Never mask all later differences after a budget split.
Restart from an aligned checkpoint for the next independent comparison.

| Scenario | Required observations |
| --- | --- |
| Move, attack, capture, harvest, deploy, self-destruct | Target identity, path, order queue, arm/expire/cancel tick, damage, death, cargo, cue sequence and RNG. |
| Build, place, repair, upgrade, cancel, sell where applicable | Eligibility, footprint, installments, power, refund, completion protection, ready marker and spawned actor. |
| Refinery, carryall, starport, palace | Retry order, cooldown, delivery owner, unloading visibility, stock contention and no cross-house blocking. |
| Fog and feedback | Compare two worlds differing only in hidden contents. Require identical unauthorized views and receipts until disclosure. Check visible effects, warnings, radar and absence of duplicate audio. |
| Session and load | Rotate all three houses through host and guest, two and three seats, bot where supported. Repeat identical command streams with camera changes, duplicate delivery, reconnect and replay. Verify authoritative outcomes and per-seat disclosures separately. |

For each row include success, rejection and a boundary case. Run real adapter
tests through the wire in addition to direct world tests. Compare only entitled
fields on clients. Verify host truth independently so filtering cannot conceal
a simulation error. Under maximum supported roster and busy synthetic maps,
record tick duration and completed passes against the existing host with the
same workload. Require sustained configured tick rate and no seat starvation.

### C. Keep Git independent of the ROM

Follow [the data boundary](../../LEGAL.md) and [existing audit instructions](../../README.md).
At review time Git tracked no files under rom/ or assets/. A local
`git rev-list --objects --all` path scan found no such prefixes or .bin,
.rom, .gen or .smd suffixes. This does not establish byte provenance.
`python3 -B tools/provenance.py public` flagged the expected packet array in
[native_and_wasm_wire_fixture](../../src/network/protocol.rs). It encodes a
constructed Join packet. Document its field layout with a reviewed provenance
comment or express it with independent field bytes. Keep the independent wire
oracle and rerun the check. Do not disable the check.

- Default tests must pass without a ROM, extraction directory or network.
  Extend [authored fixtures](../../src/test_fixtures.rs) with small invented
  maps, prices, scripts, sprite patterns and sound IDs. Generate malformed
  inputs by mutating those builders. Record seeds and construction rules.
  Commit only independently authored inputs and their expected results.
- Reject copied fragments, transcriptions of resource tables, encoded or
  compressed extracts, screenshots, audio, dumps and stock-derived goldens,
  including inline arrays, documentation, task records and test failures.
  Ignore rules alone cannot protect tracked content.
- Gate every change on the public audit and an inventory of new blobs.
  In a private authorized environment run the README local audit and the
  [ignored fixture comparison](../../src/test_fixtures/provenance.rs). Extend
  the audit to enumerate unique blobs reachable from all branches and tags,
  including renamed and deleted files. Inspect binary content, decoded literals
  and generated fixture streams against local ROM and extracted resources.
  Test detection with synthetic sentinels in plain, embedded and encoded form.
  Review short coincidences and unexplained opaque data manually.
- Record only revision, tool version, coverage, counts, paths and dispositions.
  Never log matched bytes. Any confirmed match blocks acceptance. Replace it
  with authored data and plan history cleanup under separate explicit approval.
  Recheck all refs after cleanup. Missing private evidence means the full
  provenance audit remains open.

## Delivery sequence and exit gates

1. **Baseline and hygiene.** Resolve the packet warning, inventory data and
   mode branches, run A and establish paired test helpers. Preserve a failing
   reproduction for each discovered mismatch before fixing it.
2. **Commands.** Extract context and explicit unit decisions, then facility
   actions. Run A and B per family and remove duplicate branches.
3. **Economy and simulation.** Share settlement and logistics, then isolate
   scheduling, controller, targeting and vision policies. Test seat permutations,
   budget edges and simultaneous orders after each change.
4. **Presentation and integration.** Consolidate view predicates and cue
   routing. Verify native host, browser guest, reconnect, replay, and return
   to campaign. Run the full data audit before declaring the repository clean.

For every slice run the existing checks below plus the new paired cases.
Keep changes independently revertible. Revert the failing slice if the
reference changes, a seat learns hidden state or the host falls behind.
Preserve the failing synthetic case. Do not weaken the baseline to land a slice.

```sh
python3 -B tools/provenance.py public
cargo test --locked -p openburseg --lib scheduler::replay_tests
cargo test --locked -p openburseg --lib world::network_tests
cargo test --locked --workspace
```

Completion requires a zero-difference single-player report, a passing paired
matrix with only the listed exceptions, one implementation per migrated rule,
and reviewed provenance evidence for the current tree and reachable history.
