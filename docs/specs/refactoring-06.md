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

## Single-player contract and comparison results

**Zero observable differences from pinned main in single player.** This applies
to the current branch before extraction and to every subsequent commit.
No network exception below applies to solo play. Include title navigation,
direct entry, campaign transitions, input latency in ticks, world logic,
script execution, RNG consumption, rendering, audio, save bytes and resume.
Do not use the current branch as a substitute oracle even when it passes
its own tests. Keep multiplayer reachable through a separate entry point.

This is a source comparison of the two revisions above. References to main
use paths at the pinned commit. Links open the working tree. The differences
below follow from the branches in the code. No runtime pass is claimed.
In particular, the missing-row case below is a callable edge case, not
evidence that the ordinary UI offers a nonexistent product.

### S1 — Restore title layout and navigation

Main [startup](../../src/startup.rs) uses row 20 (y=160) and the ordered
list Continue, Start, Options, Tutorial, Exit, omitting Continue without a
save. The branch moves the origin to 152 even with BURSEG_DISABLE_NETWORK,
and normally inserts Multiplayer before Exit. This changes pointer hits,
cursor position, wraparound and the action selected at a given index.

Restore main's list and y=160 for the solo route. Use one layout value for
foreground writes, point_at, [text cleanup](../../src/presentation.rs) and
[cursor drawing](../../src/presentation/startup.rs). Keep the network route
available independently, for example through a launch option opening the
existing lobby. Do not insert an extra step on ordinary startup. With and
without a save and with network support compiled in and out, compare the
title raster, pointer hits at y=159/160/167/168 and the final row, wrapping,
confirmation sounds, timeout and return from Options against main.

### S2 — Restore Starport rejection order

In main [starport_purchase](../../src/world/starport.rs) lines 416–427,
a BUILD restriction rejects with cue 47, a missing row returns false
silently, then an active frigate rejects with 47. The branch calls
starport_accepts_orders before row lookup, so a missing row plus an active
flight now plays 47. Split restriction and flight predicates and restore
the three checks in that order. Preserve the network preview's combined
predicate. Test all eight combinations of restriction, row presence and
flight with funded, available stock. Compare return, ordered cues, credits,
stock, outstanding cargo and RNG. Only an unrestricted, present row with
no flight may proceed.

### S3 — Keep compatible extensions outside the solo writer

[Snapshot loading](../../src/save.rs) now tries the main layout and a
legacy network layout containing an extra victim field per effect.
Retain the fallback for old network saves only after canonical decoding
fails. Keep the main writer, transient fields and full-payload validation.
For synthetic OBS1 and OBS2 cases compare bytes written by both revisions,
load each main save in both builds and compare the next passes. Include no
effects, several effects with IDs beginning in 0 or 1, truncation, trailing
bytes, incorrect mission and checkpoint stage. Exercise the legacy reader
separately. It must never change a valid main decode.

### S4 — Lock down already shared paths

[MissionSimulation](../../src/world/scheduler/frame.rs) already drives both
modes. Main's refinery placement logic moved into place_player_product,
and ordinary panel actions into confirm_product. Keep both extractions.
For solo preserve the mission issuer, refinery entrance offset (+2,+1),
harvester home link, failed placement retaining the ready yard, and the
order of panel cues. Test second refinery, full pool, cancel and replay
from a suspended panel. The [120-tick harness](../../src/world/scheduler/replay_tests.rs)
and [authored reference](../../tests/fixtures/mission-replay-v1.tsv) provide
a starting point. The TSV is identical across the two revisions. Its 16
digest fields do not cover the entire campaign.

## Network-only exceptions

| Boundary | Single player | Network |
| --- | --- | --- |
| Time and input | Preserve pause, modal suspension, interrupted frame cursor, retries and elapsed clocks. | Panels and local menus never stall the host. Apply commands at the authoritative tick and revalidate stale previews. |
| Script work | Preserve [PassPolicy](../../src/world/scripts.rs). UNIT gets 49 inside the logical 11 × 8 viewport or with flag 0x800, otherwise 17. | UNIT gets 49 regardless of camera, owner, fog, bot or flag. Both modes keep BUILD 3 and TEAM 1. Equal limits do not imply equal instructions consumed. |
| Perspective | Mission house, campaign diplomacy, shroud and automation. | Use the acting house for manual control and the observing seat for disclosure. Retain roster diplomacy, independent sight, budgets for each house's economy and authorized bot input. |
| Scenario | Preserve mission starts, reinforcements, ending, ceremony, save/load and progression. | Keep authored starts, roster, surrender, elimination and draw. No campaign progression writes. |
| Delivery | Preserve input, audio and publication timing from main. | Transport latency, receipts, visibility filtering and local cosmetic timing may differ. Match semantic cues once delivered to an entitled observer. |

Keep host cameras out of [spawn and carrier selection](../../src/world/transport/spawn.rs),
facility discovery and [off-map impacts](../../src/world/combat/damage/impact.rs).
Main excludes visible spawns, can reroll an edge and uses impact_cell.
The host ignores viewport exclusions and uses physical cell bounds. Retain
these fairness rules and separate cosmetic RNG per [network §3.3](network.md).
Test corner impacts and identical seeds under opposing camera positions.

Do not use a blanket multiplayer exemption. For any additional difference
record a minimal failing pair, justification, owner and regression test before
acceptance. Keep network-only verbs isolated from single player.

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

## Implementation backlog from the comparison

Each item below specifies the current difference, the change and its
acceptance case. Implement in dependency order. Keep the campaign entry
points in place while routing network callers through the same decisions.

### N1 — Preserve secondary production semantics

Main [Input::B](../../src/world/control/input.rs) checks flag 2, repair,
production, upgrade and published capacity. It calls request_production
with the retained choice without requiring a fresh menu offer. In contrast,
[SeatScene::secondary](../../src/world/control/seat.rs) hardcodes producer
kinds, omits the active-upgrade guard and sends Produce. The
[host](../../src/world/skirmish/execute.rs) then uses confirm_product, which
applies the current grid and can replace a job. A repeat and a new selection
are distinct actions.

- Extract the B decision and result cues from apply_inner. Use the same
  read-only gate for the seat. Carry repeat as a distinct intent through
  [orders](../../src/network/orders.rs) and re-evaluate it on the host.
  Bind it to the observed retained choice. Reject a changed choice or a
  newly busy producer without cancelling anything. Keep normal Produce
  on confirm_product.
- Compare retained choice absent from the menu, upgrade in progress, repair,
  capacity full, concrete/wall exceptions and Starport. Require one cue 13
  for success or the main rejection cue 47 where applicable. No duplicate
  local and replicated confirmation. A blocked repeat cannot replace a job.

### N2 — Repair independently of the current balance

Main ordinary choice -2 and Starport choice 29 check damage. The host adds
credits > 0 in issue_facility, although [set_building_repair](../../src/world/construction/production.rs)
sets the flag without charging. Extract the damaged-building eligibility
predicate and remove the network-only cash gate. Preserve ownership, live
placement and destruction checks. Leave charging to the economy visit.
Keep Starport choice 30 separate from ordinary cancellation (-3).

Test a damaged factory and Starport at zero and positive credits. Compare
repair flag immediately, health and balance after each economy visit,
replenishment, cancellation and the owner marker. A full-health building
must not start repair. Repeat with a non-host house.

### N3 — Make Starport admission and feedback consistent

Main checks aircraft availability on confirmation. SeatScene::product
checks aircraft_full and quota locally, plays 38 and drops the panel before
receiving a result. World::purchase checks revision, stock, credits and
quota, then delegates allocation. It has no matching explicit aircraft
preflight. A stale quote can therefore close a panel before host rejection.

1. Share a pure quote decision between preview and host. Use authoritative
   capacity at execution, aggregate item counts and validate the whole
   batch before debiting. Preserve signed stock and price arithmetic on the
   campaign path. Keep revision and per-house quota checks on the host.
2. Retain starport_order_batch_inner for allocation. Preserve main's row
   writeback and refund semantics. Keep host batches transactional. An
   allocation shortfall must roll back debit, cargo, RNG and revision.
3. Replace the single [host receipt slot](../../src/network/server.rs) and
   [guest summary counters](../../src/network/client.rs) as the source of
   panel completion with ordered, bounded per-command results. Keep summary
   feedback for mixed groups. Drain every result in the [match loop](../../src/bin/multiplayer/mod.rs).
   Track pending purchase by command ID and facility handle. On rejection
   keep a still-valid panel open, refresh quotes and emit 47 once. On
   acceptance close once and emit 38. Ignore replayed receipts and never
   reopen a panel the player dismissed.
4. Race two seats for the last item, fill the aircraft pool between preview
   and execution, destroy the port, and unload two houses concurrently.
   Assert one winner for one item and no cross-house frigate blocking.
   Deliver a partial group receipt and a purchase receipt in one poll in
   both orders. The panel and group summary must both update exactly once.

### N4 — Share command commitment with explicit orders and bots

Main command confirmation checks linked facilities, preserves a harvester's
attack_target, clears route and movement, and sets spice.waiting when the
selected spice neighbor differs. The explicit issue_unit tail clears both
targets for every kind. Harvest resets search_failed but skips waiting.
[Bot decisions](../../src/network/bot.rs) actually send Harvest and Move.

Extract a resolved action and a single commit function below contextual_command.
For a visible spice order use the same neighbor test, waiting latch and
carrier-link suppression. Preserve main's kind-16 exception. Route explicit
Move, Harvest and Attack through the shared commit after authorization.
Keep explicit Return, Guard and Stop distinct. Do not reinterpret an explicit
attack as a contextual entry. Cover a loaded harvester, a retained attack
target, linked carrier, blocked spice neighbor, stale target and rerouting.
Compare order, both targets, route, spice flags and the next FIELD pass.

### N5 — Resolve visible clicks without revealing hidden actors

Main applies [nearest_position](../../src/world/control.rs) for commands
other than 1 and 5 when the terrain class is below 11. Projected clicks skip
that step and bind supplied handles directly. Keep explicit handle identity.
Extract the command/terrain eligibility gate and the ordered marker scan.
Run the scan on campaign data locally and authorized markers in the seat
adapter before encoding an eligible command. Never turn an ordinary Move
or Harvest into an attack. Treat a supplied handle as final and revalidate
its identity and visibility at execution. Keep blind clicks as cells throughout
[inline assignment](../../src/world/host/orders.rs). Never search the full
world and filter only the final answer.

Test adjacent visible targets in reversed insertion order, row boundaries,
a stale handle reassigned to another occupant, an unseen spice patch and
a hidden nearer unit. Adding a hidden actor must change neither receipt nor
observable outcome. Keep MCV and Devastator arming and B cancellation on the
existing shared effect path.

### N6 — Keep selection order and friendly-building behavior

Main [MouseGroup::order](../../src/world/control/group.rs) visits active
members in selection order and respects attack_own_base. SeatScene::click
sorts handles, as the wire validator requires, and calls
prepare_own_building_click without that preference. The host permits an
owned building click only for legal entry.

- Share the hover/click decision. With protection enabled, admit eligible
  entrants and leave blocked members untouched. Select the building when
  nobody can enter. With protection disabled, carry an explicit own-attack
  request limited to the issuer's building and the campaign's eligible
  commands. Keep repair facility and entry precedence. Never broaden Attack
  authorization for allied, hidden or stale contacts.
- Keep canonical sorted unique handles on the wire. Add a bounded permutation
  for selection order, validate a bijection before mutation, execute in that
  order and map receipt bits back to canonical indices. Preserve rotating
  seat priority in [Authority::step](../../src/network/authority.rs).
- Reverse handle order relative to selection, mix a tank and harvester,
  compete for one entrance, toggle protection and replay after reconnect.
  Compare first claimant, untouched orders, focus, recall and applied bits.

### N7 — Restore Fremen target classification

In [palace_action](../../src/world/palace.rs), main resolves FIELD registration
first, then BUILD including the retained admission lookup, then requests
movement to (63,63) for an absent registration. The network branch assigns
Target::Cell(c) and continues before all three decisions.

Extract the main classifier with an explicit observation input. Use it for
visible, authorized targets. Resolve a visible unit or structure by identity,
use the campaign fallback on a known empty tile and retain a blind cell
without probing hidden admissions. Never expose raw admission indices.
Test visible moving unit, building, empty cell, index zero, hidden occupant
and a full ground pool. Compare every spawned unit's order, movement and
attack targets, health, cooldown and RNG with aligned spawn positions.
Retain the host's camera-independent origin and nonmodal missile launch.

### N8 — Keep policy decisions out of shared mechanics

- Replace the map-ID shortcut in [panel_upgrade_product](../../src/world/construction/catalog.rs)
  with an explicit projected availability input. The replica currently
  infers a projected panel from NETWORK_MAP plus absent skirmish state.
  Campaign and authority must compute the real child from live infrastructure.
  Verify losing the last prerequisite between preview and acceptance.
- Keep [UNIT dispatch](../../src/world/host.rs) budget and selected register
  independent. Extract campaign and seat controller resolution. In
  [allegiance](../../src/world/allegiance.rs) retain main's selected-Ordos
  acquisition check for solo and effective controller for seats. Test
  capture, expiry, permanent census and seat swaps.
- Preserve reverse roster order and ties in [targeting](../../src/world/combat/targeting.rs).
  Parameterize eligible opponents and exposure by observer. Keep the network
  zero-score skip only where it has the same final result as main's zero
  rejection. Test two equal positive scores, all zero, aircraft and loss
  of sight. Share the predicate with turret defense.
- Bind input interruption, outcome, automation and credit-cap iteration at
  session creation. Keep main's current-owner cap and host's all-active cap.
  Test overflow, surrender and simultaneous elimination. Keep Sell, Hold
  and Resume as existing protocol extensions isolated from campaign input.
  Main's ordinary panel exposes no Sell action. Do not add a half-cost
  refund to campaign cancellation.

## Verification design

### A. Protect main before moving code

Run the pinned reference and candidate separately with identical authored
inputs, seed, clock, logical viewport, command schedule and build profile.
Use a test-only observer if needed on the reference side. Verify observation
itself leaves the existing replay unchanged. Use S1 and S2 as regression
cases with explicit before/after expectations. Keep the main run read-only and never regenerate
the oracle from the candidate.

At every pass boundary compare progress, retries, actor visit order, clocks,
RNG state, units, buildings, admissions, script contexts, terrain, contact
order, effects, requested and committed input, sound order, camera, palette,
publication and synthetic pixels. Report the first tick, phase, actor, field,
expected and actual value with seed and input index. Require zero differences and zero single-player
exceptions. Keep negative controls for a
dropped command and an extra random draw.

Run all three playable houses at stages 1 through 9 using local installations
for stock missions. Cover each entry, first controllable frame and first
simulation visits. Include complete victory and defeat paths, branching,
checkpoint and final sequence. Supply matched input at the same logical
tick, including empty input. Compare native and browser builds against
main on the same platform with the same settings. Require exact equality
of logical pixels and audio commands at their publication boundaries.
Do not compare wall-clock scheduling jitter or device capture noise.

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

### C. Continue the existing ROM-free development practice

Follow [the data boundary](../../LEGAL.md) for all new changes. No ROM
fragments, extracted resources, encoded copies, stock dumps or stock
screenshots in source, tests, docs or task artifacts. Extend the existing
[synthetic builders](../../src/test_fixtures.rs) with invented maps, rules,
scripts, palettes and sounds. Prefer deterministic seeds and minimal
scenarios. Default tests must run without a ROM or an extraction directory.
Keep the stock comparison runs in A local and optional for ordinary CI.
Record only test identifiers and comparison results.

The public check flags the independently constructed Join packet in
[native_and_wasm_wire_fixture](../../src/network/protocol.rs). Add a
provenance comment describing the field order and little-endian values.
Keep the expected bytes independent of the encoder. Run the existing
[public check](../../README.md) unchanged.

## Delivery sequence and exit gates

| Change | Depends on | Deliverable and exit condition |
| --- | --- | --- |
| 01 | Pinned main | Add the S1–S4 synthetic cases and paired runner from A. Demonstrate S1 menu offset and S2 cue difference on the reviewed revision. Document the authored packet literal. |
| 02 | 01 | Restore S1 and S2 separately. Require A, including S3 and S4, to match main before moving shared behavior. |
| 03 | 02 | Extract N2 repair and N4 order commitment behind existing adapters. Pass B for campaign, human seats and bot callers. |
| 04 | 03 | Add N1 repeat and N6 order metadata together at the wire boundary. Round-trip native and browser messages and reject malformed permutations, duplicates and incompatible versions before execution. |
| 05 | 04 | Connect N1 and N6 callers, then N5 targeting. Pass mixed selection, authorization, seat rotation and receipt cases through the real adapters. |
| 06 | 05 | Complete N3 shared checkout and pending panel handling in [seat UI](../../src/bin/host/seat.rs) and the receipt consumer. Pass contention and reconnect cases. |
| 07 | 06 | Complete N7 and N8 in separate changes for palace, projected panels, controller, target ranking and scheduler. Pass each paired case and A after each change. |
| 08 | 07 | Run the full A and B matrices, including a network game between two loads of one campaign save. Publish the comparison summary and rule-to-caller table. |

For changed packets advance [protocol VERSION](../../src/network/protocol.rs)
from the reviewed value 1. Advance [RULES](../../src/network.rs) from 5
for changed gameplay and SCHEMA from 4 only if the replicated layout changes.
Keep compatibility checks synchronized across lobby, snapshots and replay
readers. Reject incompatible streams explicitly. Do not change campaign
formats or silently reinterpret old recordings.

For every slice run the commands below and its new paired cases. Assert a
nonzero test count for each filtered run. Keep changes independently
revertible. Revert a failing slice while retaining its synthetic regression
case. Do not weaken the reference or remove tests to land a change.

```sh
python3 -B tools/provenance.py public
cargo test --locked -p openburseg --lib scheduler::replay_tests
cargo test --locked -p openburseg --lib world::network_tests
cargo test --locked --workspace
```

Completion requires a zero-difference single-player report against pinned
main, a passing seat matrix with only the listed network exceptions, one
implementation per migrated rule and ROM-free changes. Missing single-player
coverage cannot be recorded as a pass.
